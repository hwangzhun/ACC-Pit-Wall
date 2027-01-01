// Windows 11 can style the non-client frame without sacrificing its native
// shadow, snap behavior or resize handles. Older DWM versions tie the
// one-pixel outline to the shadow, so let WebView2 draw both corners and shade.
use tauri::{Builder, Context, Manager, Wry};
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMWINDOWATTRIBUTE,
    },
};

pub fn configure(builder: Builder<Wry>, context: &mut Context<Wry>) -> Builder<Wry> {
    let Some(main) = context
        .config_mut()
        .app
        .windows
        .iter_mut()
        .find(|w| w.label == "main")
    else {
        return builder;
    };
    let native = windows_version::OsVersion::current().build >= 22000;
    main.decorations = false;
    main.shadow = native;
    main.transparent = !native;
    if !native {
        return builder
            .append_invoke_initialization_script(";window.__PITWALL_SOFT_FRAME__ = true;");
    }

    // Apply the attributes before the first visible frame. Windows handles
    // square corners while maximized or snapped, and rounds them on restore.
    main.visible = false;
    builder.setup(|app| {
        if let Some(window) = app.get_webview_window("main") {
            if let Ok(hwnd) = window.hwnd() {
                set_attribute(hwnd, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
                set_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0 as u32);
            }
            window.show()?;
        }
        Ok(())
    })
}

fn set_attribute(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, value: u32) {
    // SAFETY: Both attributes take one 32-bit value, copied during the call.
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            attribute,
            std::ptr::from_ref(&value).cast(),
            std::mem::size_of_val(&value) as u32,
        )
    };
    if let Err(error) = result {
        eprintln!("Window attribute {} unavailable: {error}", attribute.0);
    }
}
