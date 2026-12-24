use super::*;
#[test]
fn ansi_colors_keep_lua_segment_alpha() {
    let default = gpui::rgba(0xc6d0f580);
    assert_eq!(
        segments(
            "\x1b[32mgreen\x1b[38;5;196mred\x1b[38;2;1;2;3mcustom\x1b[0mreset",
            Some(default)
        ),
        vec![
            ("green".into(), Some(gpui::rgba(0x00cd0080))),
            ("red".into(), Some(gpui::rgba(0xff000080))),
            ("custom".into(), Some(gpui::rgba(0x01020380))),
            ("reset".into(), Some(default)),
        ]
    );
}

#[test]
fn prompt_colors_and_control_sequences() {
    let text = "\x1b[32m main \x1b[38;2;1;2;3m✓\x1b[0m done\x1b[K";
    let result = segments(text, None);
    assert_eq!(
        result,
        vec![
            (" main ".into(), Some(indexed(2))),
            ("✓".into(), Some(rgb(0x010203))),
            (" done".into(), None)
        ]
    );
    assert_eq!(
        segments("\x1b[38;5;196mred", None)[0].1,
        Some(rgb(0xff0000))
    );
    assert_eq!(
        segments("\x1b]0;hidden\x07ok\x1b[38;2m!", None),
        vec![("ok".into(), None), ("!".into(), None)]
    );
    assert_eq!(
        segments("\x1b[0mghost", Some(gpui::rgba(0)))[0].1,
        Some(gpui::rgba(0))
    );
}
