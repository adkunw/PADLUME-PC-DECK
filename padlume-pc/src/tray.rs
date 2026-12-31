use crate::adb::setup_adb_reverse;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIconBuilder,
};

fn create_padlume_icon() -> Icon {
    // 32x32 RGBA 2x2 modular grid icon (Turquoise, Blue, Cyan, Purple)
    let width = 32u32;
    let height = 32u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let in_left = (2..15).contains(&x);
            let in_right = (17..30).contains(&x);
            let in_top = (2..15).contains(&y);
            let in_bottom = (17..30).contains(&y);

            let color: [u8; 4] = if in_top && in_left {
                [3, 241, 216, 255] // Electric Turquoise
            } else if in_top && in_right {
                [12, 133, 252, 255] // Electric Blue
            } else if in_bottom && in_left {
                [2, 184, 232, 255] // Cyan-Blue
            } else if in_bottom && in_right {
                [69, 29, 236, 255] // Vivid Purple
            } else {
                [0, 0, 0, 0] // Transparent gap
            };

            rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }

    Icon::from_rgba(rgba, width, height).expect("Failed to create tray icon")
}

pub fn run_tray_loop(port: u16) {
    let event_loop = EventLoopBuilder::new().build();

    let tray_menu = Menu::new();
    let open_item = MenuItem::new("Open Configurator (Browser)", true, None);
    let adb_item = MenuItem::new("Setup USB (ADB Reverse)", true, None);
    let quit_item = MenuItem::new("Quit PADLUME", true, None);

    let open_id = open_item.id().clone();
    let adb_id = adb_item.id().clone();
    let quit_id = quit_item.id().clone();

    let _ = tray_menu.append_items(&[&open_item, &adb_item, &quit_item]);

    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("PADLUME - PC Control Panel")
        .with_icon(create_padlume_icon())
        .build()
        .expect("Failed to build tray icon");

    let menu_channel = MenuEvent::receiver();

    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(
            std::time::Instant::now() + std::time::Duration::from_millis(100),
        );

        if let Ok(event) = menu_channel.try_recv() {
            if event.id == open_id {
                let url = format!("http://127.0.0.1:{}", port);
                let _ = open::that(url);
            } else if event.id == adb_id {
                match setup_adb_reverse(port) {
                    Ok(msg) => println!("{}", msg),
                    Err(err) => eprintln!("{}", err),
                }
            } else if event.id == quit_id {
                *control_flow = ControlFlow::Exit;
            }
        }
    });
}
