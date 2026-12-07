use dear_imgui_rs::{InputTextMultilineFlags, StyleColor, Ui, sys};
use std::{
    ffi::{CStr, CString},
    ptr,
};

const LABEL: &CStr = c"##source";
const NORMAL: u32 = 0xffe6dcce;
const KEYWORD: u32 = 0xfff3a5cc;
const TYPE: u32 = 0xffecd18b;
const VALUE: u32 = 0xffa6d6fb;
const COMMENT: u32 = 0xff89b08a;

pub enum Event {
    Output(String),
    Finished,
}

pub fn run(
    python: bool,
    source: String,
    directory: std::path::PathBuf,
    proxy: winit::event_loop::EventLoopProxy<crate::Event>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (python, source, directory);
        for event in [
            Event::Output(
                "Scripts need the desktop app: browsers cannot run Python or Lua.".into(),
            ),
            Event::Finished,
        ] {
            let _ = proxy.send_event(crate::Event::Script(event));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::{
            io::{BufRead, BufReader, Write},
            process::{Command, Stdio},
        };
        std::thread::spawn(move || {
            let (variable, default) = if python {
                (
                    "PATACHON_PYTHON",
                    if cfg!(windows) { "python" } else { "python3" },
                )
            } else {
                ("PATACHON_LUA", "lua")
            };
            let executable = std::env::var_os(variable).unwrap_or_else(|| default.into());
            let output = (|| -> std::io::Result<_> {
                let mut command = Command::new(&executable);
                if python {
                    command.arg("-u").env("PYTHONIOENCODING", "utf-8");
                } else {
                    command.args(["-e", "io.stdout:setvbuf('line')"]);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
                }
                let mut child = command
                    .arg("-")
                    .current_dir(&directory)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()?;
                let mut stdin = child.stdin.take().expect("Piped stdin");
                let stdout = child.stdout.take().expect("Piped stdout");
                let stderr = child.stderr.take().expect("Piped stderr");
                let feed = std::thread::spawn(move || stdin.write_all(source.as_bytes()));
                let read = |source: Box<dyn std::io::Read + Send>, label: &'static str| {
                    let proxy = proxy.clone();
                    std::thread::spawn(move || -> std::io::Result<()> {
                        let mut reader = BufReader::new(source);
                        let mut bytes = Vec::new();
                        while reader.read_until(b'\n', &mut bytes)? > 0 {
                            let text = String::from_utf8_lossy(&bytes);
                            let text = text.trim_end_matches(['\r', '\n']);
                            if proxy
                                .send_event(crate::Event::Script(Event::Output(format!(
                                    "[{label}] {text}"
                                ))))
                                .is_err()
                            {
                                break;
                            }
                            bytes.clear();
                        }
                        Ok(())
                    })
                };
                let streams = [
                    read(Box::new(stdout), default),
                    read(Box::new(stderr), default),
                ];
                let status = child.wait();
                let input = feed
                    .join()
                    .map_err(|_| std::io::Error::other("Script input writer panicked"))?;
                for stream in streams {
                    stream
                        .join()
                        .map_err(|_| std::io::Error::other("Script output reader panicked"))??;
                }
                let status = status?;
                if status.success() {
                    input?;
                }
                Ok(status)
            })();
            let message = match output {
                Ok(status) if !status.success() => Some(format!("[{default}] {status}")),
                Ok(_) => None,
                Err(error) => Some(format!(
                    "Could not run {executable:?}: {error}. Set {variable} to the interpreter path."
                )),
            };
            if let Some(message) = message {
                let _ = proxy.send_event(crate::Event::Script(Event::Output(message)));
            }
            let _ = proxy.send_event(crate::Event::Script(Event::Finished));
        });
    }
}

pub fn edit(ui: &Ui, source: &mut String, editable: bool) -> bool {
    let child_name = ui.with_bound_context(|| unsafe {
        let parent = &*sys::igGetCurrentWindowRead();
        let id = sys::igGetID_Str(LABEL.as_ptr());
        let name = CStr::from_ptr(parent.Name).to_string_lossy();
        (
            id,
            CString::new(format!("{name}/{}_{id:08X}", LABEL.to_string_lossy())).unwrap(),
        )
    });
    let available = ui.content_region_avail();
    let changed = {
        let _hide = ui.push_style_color(StyleColor::Text, [0.0; 4]);
        let flags = InputTextMultilineFlags::ALLOW_TAB_INPUT
            | if editable {
                InputTextMultilineFlags::empty()
            } else {
                InputTextMultilineFlags::READ_ONLY
            };
        ui.input_text_multiline("##source", source, available)
            .flags(flags)
            .build()
    };
    ui.with_bound_context(|| unsafe {
        // The native multiline child owns the scrollbar, caret and selection. Paint only its text.
        let (id, name) = child_name;
        let Some(child) = sys::igFindWindowByName(name.as_ptr()).as_ref() else {
            return;
        };
        let style = &*sys::igGetStyle();
        let font = sys::igGetFont();
        let size = sys::igGetFontSize();
        let active = sys::igGetInputTextState(id).as_ref();
        let scroll = active
            .filter(|_| sys::igGetActiveID() == id)
            .map_or(0.0, |state| state.Scroll.x);
        let clip = sys::ImVec4_c {
            x: child.ClipRect.Min.x,
            y: child.ClipRect.Min.y,
            z: child.ClipRect.Max.x,
            w: child.ClipRect.Max.y,
        };
        let x = child.DC.CursorStartPos.x + style.FramePadding.x - scroll;
        let mut y = child.DC.CursorStartPos.y + style.FramePadding.y;
        let mut block = false;
        for line in source.split('\n') {
            if y >= clip.w {
                break;
            }
            let visible = y + size >= clip.y;
            let mut px = x;
            let mut rest = line;
            while !rest.is_empty() {
                let (length, color) = token(rest, &mut block);
                let (text, next) = rest.split_at(length);
                rest = next;
                if visible {
                    let start = text.as_ptr().cast();
                    let end = text.as_ptr().add(text.len()).cast();
                    if px < clip.z {
                        sys::ImDrawList_AddText_FontPtr(
                            child.DrawList,
                            font,
                            size,
                            sys::ImVec2_c { x: px, y },
                            color,
                            start,
                            end,
                            0.0,
                            &clip,
                        );
                    }
                    px += sys::ImFont_CalcTextSizeA(
                        font,
                        size,
                        f32::MAX,
                        0.0,
                        start,
                        end,
                        ptr::null_mut(),
                    )
                    .x;
                }
            }
            y += size;
        }
    });
    changed
}

fn token(text: &str, block: &mut bool) -> (usize, u32) {
    if *block || text.starts_with("/*") {
        let start = if *block { 0 } else { 2 };
        if let Some(end) = text[start..].find("*/") {
            *block = false;
            return (start + end + 2, COMMENT);
        }
        *block = true;
        return (text.len(), COMMENT);
    }
    if text.starts_with("//") {
        return (text.len(), COMMENT);
    }
    if text.starts_with('#') {
        return (text.len(), KEYWORD);
    }
    let bytes = text.as_bytes();
    let first = bytes[0];
    if first.is_ascii_alphabetic() || first == b'_' {
        let len = bytes
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
            .count();
        let word = &text[..len];
        let color = match word {
            "return" | "if" | "else" | "for" | "while" | "do" | "break" | "continue"
            | "discard" | "switch" | "case" | "default" | "const" | "in" | "out" | "inout"
            | "uniform" | "struct" => KEYWORD,
            "void" | "float" | "double" | "int" | "uint" | "bool" | "sampler2D" => TYPE,
            "true" | "false" => VALUE,
            _ if ["vec", "ivec", "uvec", "bvec", "dvec", "mat"]
                .into_iter()
                .any(|prefix| {
                    word.strip_prefix(prefix).is_some_and(|tail| {
                        matches!(
                            tail,
                            "2" | "3"
                                | "4"
                                | "2x2"
                                | "2x3"
                                | "2x4"
                                | "3x2"
                                | "3x3"
                                | "3x4"
                                | "4x2"
                                | "4x3"
                                | "4x4"
                        )
                    })
                }) =>
            {
                TYPE
            }
            _ => NORMAL,
        };
        return (len, color);
    }
    if first.is_ascii_digit() || (first == b'.' && bytes.get(1).is_some_and(u8::is_ascii_digit)) {
        let mut len = 1;
        while let Some(&next) = bytes.get(len) {
            if !(next.is_ascii_alphanumeric()
                || next == b'.'
                || (matches!(next, b'-' | b'+') && matches!(bytes[len - 1], b'e' | b'E')))
            {
                break;
            }
            len += 1;
        }
        return (len, VALUE);
    }
    let first = text.chars().next().unwrap();
    (first.len_utf8(), NORMAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_tokens_and_continues_block_comments_across_lines() {
        let mut block = false;
        assert_eq!(token("vec4 material", &mut block), (4, TYPE));
        assert_eq!(token("return vec4", &mut block), (6, KEYWORD));
        assert_eq!(token("1.2e-3 + x", &mut block), (6, VALUE));
        assert_eq!(token("/* across", &mut block), (9, COMMENT));
        assert!(block);
        assert_eq!(token(" lines */ 1.0", &mut block), (9, COMMENT));
        assert!(!block);
        assert_eq!(token("π", &mut block), (2, NORMAL));
    }
}
