use crate::{
    message,
    settings::{Settings, PRESETS},
    Result,
};
use rfd::{FileDialog, MessageLevel};
use std::{collections::BTreeMap, env, process::Command};
use tao::{
    event::{Event, StartCause},
    event_loop::{ControlFlow, EventLoopBuilder},
};
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
    Icon, TrayIconBuilder,
};

#[cfg(windows)]
fn icon() -> Result<Icon> {
    Ok(Icon::from_resource(32512, None)?)
}

#[cfg(not(windows))]
fn icon() -> Result<Icon> {
    let mut rgba = Vec::new();
    for y in 0..32 {
        for x in 0..32 {
            let back = (4..24).contains(&x) && (3..23).contains(&y);
            let front = (10..29).contains(&x) && (9..29).contains(&y);
            let color = if front && (x == 10 || y == 9) {
                [12, 66, 72, 255]
            } else if front {
                [66, 210, 175, 255]
            } else if back {
                [29, 117, 115, 255]
            } else {
                [0, 0, 0, 0]
            };
            rgba.extend(color);
        }
    }
    Ok(Icon::from_rgba(rgba, 32, 32)?)
}

pub fn run() -> Result<()> {
    let mut config = Settings::load()?;
    let event_loop = EventLoopBuilder::<MenuEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    let event_loop = {
        let mut event_loop = event_loop;
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
        event_loop
    };
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |event| {
        let _ = proxy.send_event(event);
    }));
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("copy", "Clean Copy…", true, None))?;
    menu.append(&PredefinedMenuItem::separator())?;
    let git = CheckMenuItem::with_id("git", "Respect .gitignore", true, config.gitignore, None);
    menu.append(&git)?;
    let groups = Submenu::new("Excluded folders", true);
    let mut checks = Vec::new();
    for (i, (label, _)) in PRESETS.iter().enumerate() {
        let check = CheckMenuItem::new(label, true, config.presets[i], None);
        groups.append(&check)?;
        checks.push(check);
    }
    groups.append(&PredefinedMenuItem::separator())?;
    groups.append(&MenuItem::with_id(
        "add",
        "Exclude a folder by name…",
        true,
        None,
    ))?;
    let remove = Submenu::new("Remove custom exclusion", !config.custom.is_empty());
    let mut custom = BTreeMap::new();
    for name in &config.custom {
        let item = MenuItem::new(name, true, None);
        remove.append(&item)?;
        custom.insert(name.clone(), item);
    }
    groups.append(&remove)?;
    menu.append(&groups)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&MenuItem::with_id("quit", "Quit Clean Copy", true, None))?;
    let mut builder = Some(
        TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon(icon()?)
            .with_tooltip("Clean Copy"),
    );
    let mut tray = None;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        if let Event::NewEvents(StartCause::Init) = event {
            match builder.take().unwrap().build() {
                Ok(icon) => tray = Some(icon),
                Err(e) => {
                    message(MessageLevel::Error, &e.to_string());
                    *flow = ControlFlow::Exit;
                }
            }
        }
        if let Event::UserEvent(event) = event {
            let action = || -> Result<()> {
                let mut next = config.clone();
                match event.id.0.as_str() {
                    "quit" => {
                        tray.take();
                        *flow = ControlFlow::Exit;
                        return Ok(());
                    }
                    "copy" => {
                        Command::new(env::current_exe()?).arg("copy").spawn()?;
                        return Ok(());
                    }
                    "git" => next.gitignore = git.is_checked(),
                    "add" => {
                        let Some(path) = FileDialog::new()
                            .set_title("Exclude folders with this name")
                            .pick_folder()
                        else {
                            return Ok(());
                        };
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .ok_or("Select a folder with a Unicode name below the drive root.")?;
                        if !next.custom.insert(name.into()) {
                            return Ok(());
                        }
                        next.save()?;
                        let item = MenuItem::new(name, true, None);
                        remove.append(&item)?;
                        custom.insert(name.into(), item);
                        remove.set_enabled(true);
                        config = next;
                        return Ok(());
                    }
                    _ => {
                        if let Some(i) = checks.iter().position(|c| c.id() == &event.id) {
                            next.presets[i] = checks[i].is_checked();
                        } else if let Some((name, item)) =
                            custom.iter().find(|(_, c)| c.id() == &event.id)
                        {
                            let name = name.clone();
                            next.custom.remove(&name);
                            next.save()?;
                            remove.remove(item)?;
                            custom.remove(&name);
                            remove.set_enabled(!custom.is_empty());
                            config = next;
                            return Ok(());
                        } else {
                            return Ok(());
                        }
                    }
                }
                next.save()?;
                config = next;
                Ok(())
            };
            let mut action = action;
            if let Err(e) = action() {
                git.set_checked(config.gitignore);
                for (i, check) in checks.iter().enumerate() {
                    check.set_checked(config.presets[i]);
                }
                message(MessageLevel::Error, &e.to_string());
            }
        }
    })
}
