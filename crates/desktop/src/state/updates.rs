use gpui::Context;

use crate::components::ToastKind;
use crate::runtime::{spawn_tokio, spawn_tokio_stream};
use crate::updater::{self, UpdateProgress};

use super::{CometApp, format_bytes};

impl CometApp {
    pub fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.checking_updates || self.updating_app {
            return;
        }
        self.checking_updates = true;
        if manual {
            self.notify_toast(ToastKind::Info, "Checking for Comet Desktop updates...", cx);
        }

        let rx = spawn_tokio(async move { updater::check_for_update(manual).await });
        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.checking_updates = false;
                match res {
                    Ok(Some(update)) => {
                        let version = update.version.clone();
                        this.available_update = Some(update);
                        this.notify_toast(
                            ToastKind::Info,
                            format!("Comet Desktop v{version} is available!"),
                            cx,
                        );
                    }
                    Ok(None) => {
                        if manual {
                            this.notify_toast(
                                ToastKind::Success,
                                format!(
                                    "You're on the latest version (v{})",
                                    updater::CURRENT_VERSION
                                ),
                                cx,
                            );
                        }
                    }
                    Err(err) => {
                        if manual {
                            this.notify_toast(
                                ToastKind::Error,
                                format!("Update check failed: {err}"),
                                cx,
                            );
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_available_update(&mut self, cx: &mut Context<Self>) {
        if self.updating_app {
            return;
        }
        let Some(update) = self.available_update.clone() else {
            return;
        };
        self.updating_app = true;
        self.update_progress = Some(0.0);
        self.update_detail = Some("Connecting...".to_string());
        cx.notify();

        let mut rx = spawn_tokio_stream(move |tx| {
            Box::pin(async move {
                updater::download_and_install_stream(&update, tx).await;
            })
        });

        cx.spawn(async move |this, cx| {
            while let Some(ev) = rx.recv().await {
                let _ = this.update(cx, |this, cx| {
                    match ev {
                        UpdateProgress::Downloading {
                            downloaded,
                            total,
                            percent,
                        } => {
                            this.update_progress = Some(percent);
                            this.update_detail = Some(match total {
                                Some(t) if t > 0 => {
                                    format!("{} / {}", format_bytes(downloaded), format_bytes(t))
                                }
                                _ => format_bytes(downloaded),
                            });
                        }
                        UpdateProgress::Installing => {
                            this.update_progress = Some(1.0);
                            this.update_detail = Some("Installing & restarting...".to_string());
                        }
                        UpdateProgress::Done(exe_path) => {
                            this.updating_app = false;
                            if let Err(err) = updater::relaunch_and_exit(&exe_path) {
                                this.update_progress = None;
                                this.update_detail = None;
                                this.notify_toast(ToastKind::Error, err, cx);
                            }
                        }
                        UpdateProgress::Failed(err) => {
                            this.updating_app = false;
                            this.update_progress = None;
                            this.update_detail = None;
                            this.notify_toast(
                                ToastKind::Error,
                                format!("Update failed: {err}"),
                                cx,
                            );
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
