#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod install;

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use gpui::{
    App, AppContext, Bounds, Context, FontWeight, Hsla, Image, ImageFormat, ObjectFit,
    SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions, div, img, prelude::*, px,
    relative, rgb, rgba, size,
};

use crate::install::{
    APP_VERSION, InstallOptions, InstallProgress, default_install_dir, has_embedded_binary,
    launch_installed, run_install,
};

const LOGO_PNG: &[u8] = include_bytes!("../../desktop/assets/icon.png");

fn bg() -> Hsla {
    rgb(0x09090c).into()
}
fn surface() -> Hsla {
    rgb(0x121116).into()
}
fn surface_2() -> Hsla {
    rgb(0x18171e).into()
}
fn surface_hover() -> Hsla {
    rgb(0x21202a).into()
}
fn inset_bg() -> Hsla {
    rgb(0x0d0d12).into()
}
fn border_subtle() -> Hsla {
    rgba(0xffffff12).into()
}
fn border_card() -> Hsla {
    rgba(0xffffff18).into()
}
fn heading() -> Hsla {
    rgb(0xffffff).into()
}
fn text_col() -> Hsla {
    rgb(0xe2e3f0).into()
}
fn muted() -> Hsla {
    rgb(0x9c9db6).into()
}
fn subtle() -> Hsla {
    rgb(0x6e7089).into()
}
fn primary_blue() -> Hsla {
    rgb(0x1a6dff).into()
}
fn primary_blue_hover() -> Hsla {
    rgb(0x145ee6).into()
}
fn accent() -> Hsla {
    rgb(0x9cc4ff).into()
}
fn accent_soft() -> Hsla {
    rgba(0x1a6dff24).into()
}
fn success() -> Hsla {
    rgb(0x6ee7b7).into()
}
fn success_bg() -> Hsla {
    rgba(0x6ee7b71e).into()
}
fn danger() -> Hsla {
    rgb(0xfda4af).into()
}
fn danger_bg() -> Hsla {
    rgba(0xf43f5e20).into()
}

fn tokio_rt() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

fn logo_image() -> Arc<Image> {
    static IMG: OnceLock<Arc<Image>> = OnceLock::new();
    Arc::clone(IMG.get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Png, LOGO_PNG.to_vec()))))
}

#[derive(Debug, Clone)]
enum SetupStage {
    Configure,
    Installing { percent: f32, message: String },
    Complete { exe_path: PathBuf },
    Failed { error: String },
}

struct CometInstallerApp {
    install_dir: PathBuf,
    create_desktop_shortcut: bool,
    create_start_menu_shortcut: bool,
    launch_after_install: bool,
    stage: SetupStage,
}

impl CometInstallerApp {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            install_dir: default_install_dir(),
            create_desktop_shortcut: true,
            create_start_menu_shortcut: true,
            launch_after_install: true,
            stage: SetupStage::Configure,
        }
    }

    fn browse_folder(&mut self, cx: &mut Context<Self>) {
        let current = self.install_dir.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new().set_title("Choose Comet installation folder");
            if current.exists() {
                dialog = dialog.set_directory(&current);
            }
            let _ = tx.send(dialog.pick_folder());
        });

        cx.spawn(async move |this, cx| {
            if let Ok(Some(picked)) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    this.install_dir = if picked
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.eq_ignore_ascii_case("Comet"))
                    {
                        picked
                    } else {
                        picked.join("Comet")
                    };
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn start_install(&mut self, cx: &mut Context<Self>) {
        let opts = InstallOptions {
            install_dir: self.install_dir.clone(),
            create_desktop_shortcut: self.create_desktop_shortcut,
            create_start_menu_shortcut: self.create_start_menu_shortcut,
            launch_after_install: self.launch_after_install,
        };
        let auto_launch = opts.launch_after_install;

        self.stage = SetupStage::Installing {
            percent: 0.05,
            message: "Starting installation...".to_string(),
        };
        cx.notify();

        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        tokio_rt().spawn(async move {
            run_install(opts, tx).await;
        });

        cx.spawn(async move |this, cx| {
            while let Some(ev) = rx.recv().await {
                let mut should_exit = false;
                let _ = this.update(cx, |this, cx| {
                    match ev {
                        InstallProgress::Step { percent, message } => {
                            this.stage = SetupStage::Installing { percent, message };
                        }
                        InstallProgress::Finished { exe_path } => {
                            if auto_launch && launch_installed(&exe_path).is_ok() {
                                should_exit = true;
                            }
                            this.stage = SetupStage::Complete { exe_path };
                        }
                        InstallProgress::Failed(error) => {
                            this.stage = SetupStage::Failed { error };
                        }
                    }
                    cx.notify();
                });
                if should_exit {
                    std::process::exit(0);
                }
            }
        })
        .detach();
    }
}

impl Render for CometInstallerApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = div()
            .px(px(26.0))
            .py(px(20.0))
            .border_b_1()
            .border_color(border_subtle())
            .bg(surface())
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        div()
                            .w(px(42.0))
                            .h(px(42.0))
                            .rounded(px(12.0))
                            .bg(surface_2())
                            .border_1()
                            .border_color(border_card())
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                img(logo_image())
                                    .w(px(34.0))
                                    .h(px(34.0))
                                    .object_fit(ObjectFit::Contain),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(17.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(heading())
                                            .child("Comet Setup"),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(999.0))
                                            .bg(accent_soft())
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(accent())
                                            .child(SharedString::from(format!("v{APP_VERSION}"))),
                                    ),
                            )
                            .child(div().text_size(px(12.0)).text_color(muted()).child(
                                "Release Publisher for GitHub, Modrinth, Hangar & CurseForge",
                            )),
                    ),
            )
            .child(
                div()
                    .px(px(9.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(surface_2())
                    .border_1()
                    .border_color(border_subtle())
                    .text_size(px(11.0))
                    .text_color(subtle())
                    .child(if has_embedded_binary() {
                        "Offline Installer"
                    } else {
                        "Online Installer"
                    }),
            );

        let body = match &self.stage {
            SetupStage::Configure => {
                let path_display = self.install_dir.display().to_string();
                let desktop_sc = self.create_desktop_shortcut;
                let start_sc = self.create_start_menu_shortcut;
                let launch = self.launch_after_install;

                div()
                    .flex_1()
                    .p(px(26.0))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(20.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(18.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(heading())
                                            .child("Install Location"),
                                    )
                                    .child(
                                        div()
                                            .px(px(14.0))
                                            .py(px(10.0))
                                            .rounded(px(12.0))
                                            .bg(inset_bg())
                                            .border_1()
                                            .border_color(border_card())
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(10.0))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .text_size(px(12.5))
                                                    .text_color(text_col())
                                                    .truncate()
                                                    .child(SharedString::from(path_display)),
                                            )
                                            .child(
                                                div()
                                                    .id("browse-dir-btn")
                                                    .px(px(12.0))
                                                    .py(px(6.0))
                                                    .rounded(px(8.0))
                                                    .bg(surface_2())
                                                    .border_1()
                                                    .border_color(border_card())
                                                    .hover(|s| s.bg(surface_hover()))
                                                    .cursor_pointer()
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(heading())
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.browse_folder(cx);
                                                    }))
                                                    .child("Browse..."),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(heading())
                                            .child("Shortcuts & Preferences"),
                                    )
                                    .child(checkbox_row(
                                        "opt-desktop",
                                        "Create Desktop shortcut",
                                        "Adds a Comet icon directly to your Windows Desktop.",
                                        desktop_sc,
                                        cx.listener(|this, _, _, cx| {
                                            this.create_desktop_shortcut =
                                                !this.create_desktop_shortcut;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(checkbox_row(
                                        "opt-startmenu",
                                        "Add to Start Menu",
                                        "Lets you search and launch Comet from Windows Start.",
                                        start_sc,
                                        cx.listener(|this, _, _, cx| {
                                            this.create_start_menu_shortcut =
                                                !this.create_start_menu_shortcut;
                                            cx.notify();
                                        }),
                                    ))
                                    .child(checkbox_row(
                                        "opt-launch",
                                        "Launch Comet after installing",
                                        "Automatically opens Comet once setup finishes.",
                                        launch,
                                        cx.listener(|this, _, _, cx| {
                                            this.launch_after_install = !this.launch_after_install;
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pt(px(12.0))
                            .border_t_1()
                            .border_color(border_subtle())
                            .child(
                                div()
                                    .id("setup-cancel")
                                    .px(px(16.0))
                                    .py(px(9.0))
                                    .rounded(px(999.0))
                                    .bg(surface_2())
                                    .hover(|s| s.bg(surface_hover()))
                                    .cursor_pointer()
                                    .text_size(px(13.0))
                                    .text_color(muted())
                                    .on_click(|_, _, _| std::process::exit(0))
                                    .child("Cancel"),
                            )
                            .child(
                                div()
                                    .id("setup-install")
                                    .px(px(24.0))
                                    .py(px(10.0))
                                    .rounded(px(999.0))
                                    .bg(primary_blue())
                                    .hover(|s| s.bg(primary_blue_hover()))
                                    .cursor_pointer()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(heading())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_install(cx);
                                    }))
                                    .child("Install Comet"),
                            ),
                    )
                    .into_any_element()
            }
            SetupStage::Installing { percent, message } => {
                let pct = (*percent).clamp(0.0, 1.0);
                let pct_label = format!("{}%", (pct * 100.0).round() as u32);
                div()
                    .flex_1()
                    .p(px(28.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(18.0))
                    .child(
                        div()
                            .text_size(px(17.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(heading())
                            .child("Installing Comet..."),
                    )
                    .child(
                        div()
                            .w(px(420.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w_full()
                                    .h(px(8.0))
                                    .rounded(px(999.0))
                                    .bg(surface_2())
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(pct))
                                            .rounded(px(999.0))
                                            .bg(primary_blue()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(muted())
                                            .child(SharedString::from(message.clone())),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(accent())
                                            .child(SharedString::from(pct_label)),
                                    ),
                            ),
                    )
                    .into_any_element()
            }
            SetupStage::Complete { exe_path } => {
                let exe_clone = exe_path.clone();
                let dir_display = self.install_dir.display().to_string();
                div()
                    .flex_1()
                    .p(px(28.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .w(px(52.0))
                            .h(px(52.0))
                            .rounded(px(16.0))
                            .bg(success_bg())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(24.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(success())
                            .child("✓"),
                    )
                    .child(
                        div()
                            .text_size(px(19.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(heading())
                            .child("Comet is installed"),
                    )
                    .child(
                        div()
                            .px(px(14.0))
                            .py(px(8.0))
                            .rounded(px(10.0))
                            .bg(inset_bg())
                            .border_1()
                            .border_color(border_subtle())
                            .text_size(px(12.0))
                            .text_color(muted())
                            .child(SharedString::from(dir_display)),
                    )
                    .child(
                        div()
                            .mt(px(8.0))
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .id("setup-close")
                                    .px(px(18.0))
                                    .py(px(10.0))
                                    .rounded(px(999.0))
                                    .bg(surface_2())
                                    .hover(|s| s.bg(surface_hover()))
                                    .cursor_pointer()
                                    .text_size(px(13.0))
                                    .text_color(muted())
                                    .on_click(|_, _, _| std::process::exit(0))
                                    .child("Close"),
                            )
                            .child(
                                div()
                                    .id("setup-launch")
                                    .px(px(24.0))
                                    .py(px(10.0))
                                    .rounded(px(999.0))
                                    .bg(primary_blue())
                                    .hover(|s| s.bg(primary_blue_hover()))
                                    .cursor_pointer()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(heading())
                                    .on_click(move |_, _, _| {
                                        let _ = launch_installed(&exe_clone);
                                        std::process::exit(0);
                                    })
                                    .child("Launch Comet"),
                            ),
                    )
                    .into_any_element()
            }
            SetupStage::Failed { error } => div()
                .flex_1()
                .p(px(28.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(14.0))
                .child(
                    div()
                        .w(px(48.0))
                        .h(px(48.0))
                        .rounded(px(14.0))
                        .bg(danger_bg())
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(danger())
                        .child("!"),
                )
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(heading())
                        .child("Installation failed"),
                )
                .child(
                    div()
                        .max_w(px(440.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .rounded(px(10.0))
                        .bg(danger_bg())
                        .text_size(px(12.5))
                        .text_color(danger())
                        .text_center()
                        .child(SharedString::from(error.clone())),
                )
                .child(
                    div()
                        .id("setup-retry")
                        .mt(px(6.0))
                        .px(px(20.0))
                        .py(px(9.0))
                        .rounded(px(999.0))
                        .bg(surface_2())
                        .hover(|s| s.bg(surface_hover()))
                        .cursor_pointer()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(heading())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.stage = SetupStage::Configure;
                            cx.notify();
                        }))
                        .child("Back"),
                )
                .into_any_element(),
        };

        div()
            .size_full()
            .bg(bg())
            .text_color(text_col())
            .flex()
            .flex_col()
            .child(header)
            .child(body)
    }
}

fn checkbox_row(
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    checked: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(14.0))
        .py(px(10.0))
        .rounded(px(12.0))
        .bg(if checked { surface() } else { inset_bg() })
        .border_1()
        .border_color(if checked {
            border_card()
        } else {
            border_subtle()
        })
        .hover(|s| s.bg(surface_2()))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(12.0))
        .on_click(on_click)
        .child(
            div()
                .w(px(20.0))
                .h(px(20.0))
                .flex_shrink_0()
                .rounded(px(6.0))
                .bg(if checked { primary_blue() } else { surface_2() })
                .border_1()
                .border_color(if checked {
                    primary_blue()
                } else {
                    border_card()
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .font_weight(FontWeight::BOLD)
                .text_color(heading())
                .child(if checked { "✓" } else { "" }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(heading())
                        .child(title),
                )
                .child(div().text_size(px(11.5)).text_color(muted()).child(desc)),
        )
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(620.0), px(520.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(560.0), px(480.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Comet Setup".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        cx.open_window(options, |_window, cx| cx.new(CometInstallerApp::new))
            .detach();
        cx.activate(true);
    });
}
