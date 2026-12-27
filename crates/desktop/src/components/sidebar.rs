use comet_core::ProjectConfig;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, relative, rgba};

use crate::components::{status_dot, ui_icon};
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub fn render_sidebar(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let active_route = app.route.clone();
    let projects: Vec<&ProjectConfig> = app.projects.iter().collect();
    let project_count = projects.len();

    let username = app
        .account
        .as_ref()
        .map(|u| u.username.clone())
        .unwrap_or_else(|| "local".to_string());
    let avatar_initial = username
        .chars()
        .next()
        .unwrap_or('C')
        .to_uppercase()
        .to_string();
    let subtitle = app
        .account
        .as_ref()
        .and_then(|u| u.email.clone())
        .unwrap_or_else(|| "Comet Workspace".to_string());

    div()
        .w(px(theme::SIDEBAR_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(theme::sidebar_bg())
        .border_r_1()
        .border_color(theme::border_subtle())
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .pt(px(14.0))
                .pb(px(10.0))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(nav_item(
                    "nav-overview",
                    "folder",
                    "Overview",
                    matches!(active_route, Route::Overview),
                    cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Overview, cx);
                    }),
                ))
                .child(nav_item(
                    "nav-publish",
                    "rocket",
                    "Publish",
                    matches!(active_route, Route::Publish),
                    cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Publish, cx);
                    }),
                ))
                .child(nav_item(
                    "nav-tools",
                    "terminal",
                    "CLI Tools",
                    matches!(active_route, Route::Tools(_)),
                    cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Tools(ToolTab::Inspect), cx);
                    }),
                )),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .px(px(12.0))
                .pt(px(10.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::subtle())
                                .child("PROJECTS"),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(1.5))
                                .rounded(theme::radius_full())
                                .bg(rgba(0xffffff0a))
                                .text_size(px(10.5))
                                .text_color(theme::muted())
                                .child(project_count.to_string()),
                        ),
                )
                .child(
                    div()
                        .id("sidebar-projects-list")
                        .flex_1()
                        .overflow_y_scroll()
                        .track_scroll(app.sidebar_scroll.handle())
                        .on_scroll(app.sidebar_scroll.wheel_handler())
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .children(projects.into_iter().map(|project| {
                            let repo = project.repo_full_name.clone();
                            let is_active =
                                matches!(&active_route, Route::Project(r) if r == &repo);
                            let initial = project
                                .display_name
                                .chars()
                                .next()
                                .unwrap_or('C')
                                .to_uppercase()
                                .to_string();
                            let active_count = project.targets.iter().filter(|t| t.enabled).count();
                            let display_name = SharedString::from(project.display_name.clone());
                            let id = SharedString::from(format!("sidebar-proj-{}", project.id));

                            div()
                                .id(id)
                                .px(px(10.0))
                                .py(px(8.0))
                                .rounded(theme::radius_lg())
                                .bg(if is_active {
                                    rgba(0xffffff14).into()
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(rgba(0xffffff0c)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .on_click(cx.listener(move |this, _ev, _window, cx| {
                                    this.open_project(repo.clone(), cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(9.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .w(px(24.0))
                                                .h(px(24.0))
                                                .rounded(theme::radius_sm())
                                                .bg(theme::accent_soft())
                                                .text_color(theme::accent())
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .flex_shrink_0()
                                                .child(initial),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(if is_active {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .text_color(if is_active {
                                                    theme::heading()
                                                } else {
                                                    theme::muted()
                                                })
                                                .truncate()
                                                .child(display_name),
                                        ),
                                )
                                .child(div().flex().items_center().gap(px(6.0)).child(status_dot(
                                    SharedString::from(format!("proj-dot-{}", project.id)),
                                    if active_count > 0 {
                                        theme::success()
                                    } else {
                                        theme::subtle()
                                    },
                                    false,
                                )))
                        })),
                ),
        )
        .when_some(app.available_update.as_ref(), |el, update| {
            let version = update.version.clone();
            let updating = app.updating_app;
            let pct = app.update_progress.unwrap_or(0.0).clamp(0.0, 1.0);
            let pct_label = format!("{}%", (pct * 100.0).round() as u32);
            let detail = app
                .update_detail
                .clone()
                .unwrap_or_else(|| "Ready to install".to_string());

            el.child(
                div().px(px(12.0)).pb(px(10.0)).child(
                    div()
                        .p(px(12.0))
                        .rounded(theme::radius_xl())
                        .bg(theme::surface())
                        .border_1()
                        .border_color(if updating {
                            rgba(0x9cc4ff38).into()
                        } else {
                            theme::border_card()
                        })
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(9.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .w(px(28.0))
                                                .h(px(28.0))
                                                .flex_shrink_0()
                                                .rounded(theme::radius_md())
                                                .bg(theme::accent_soft())
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(ui_icon("rocket", 13.5, theme::accent())),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .text_size(px(12.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(theme::heading())
                                                        .truncate()
                                                        .child(SharedString::from(format!(
                                                            "Comet v{version}"
                                                        ))),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(theme::muted())
                                                        .truncate()
                                                        .child(if updating {
                                                            "Downloading update"
                                                        } else {
                                                            "Update available"
                                                        }),
                                                ),
                                        ),
                                )
                                .when(updating, |row| {
                                    row.child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::accent_bright())
                                            .child(SharedString::from(pct_label)),
                                    )
                                }),
                        )
                        .child(if updating {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(5.0))
                                        .rounded(theme::radius_full())
                                        .bg(theme::inset_panel())
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .h_full()
                                                .w(relative(pct.max(0.04)))
                                                .rounded(theme::radius_full())
                                                .bg(theme::primary_blue()),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::subtle())
                                        .truncate()
                                        .child(SharedString::from(detail)),
                                )
                                .into_any_element()
                        } else {
                            div()
                                .id("sidebar-update-btn")
                                .w_full()
                                .py(px(7.0))
                                .rounded(theme::radius_full())
                                .bg(theme::primary_blue())
                                .hover(|s| s.bg(theme::primary_blue_hover()))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .on_click(cx.listener(|this, _ev, _window, cx| {
                                    this.install_available_update(cx);
                                }))
                                .child("Download & Restart")
                                .into_any_element()
                        }),
                ),
            )
        })
        .child(
            div()
                .p(px(12.0))
                .border_t_1()
                .border_color(theme::border_subtle())
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(9.0))
                        .rounded(theme::radius_lg())
                        .bg(theme::surface())
                        .border_1()
                        .border_color(theme::border_card())
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(9.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .flex_shrink_0()
                                        .rounded(theme::radius_full())
                                        .bg(theme::accent_soft())
                                        .text_color(theme::accent())
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(avatar_initial),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::heading())
                                                .truncate()
                                                .child(SharedString::from(format!("@{username}"))),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(theme::muted())
                                                .truncate()
                                                .child(subtitle),
                                        ),
                                ),
                        )
                        .child(if app.account.is_some() {
                            div()
                                .id("sidebar-signout")
                                .w(px(28.0))
                                .h(px(28.0))
                                .flex_shrink_0()
                                .rounded(theme::radius_md())
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(theme::danger_bg()))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _ev, _window, cx| {
                                    this.sign_out(cx);
                                }))
                                .child(ui_icon("logout", 14.0, theme::muted()))
                                .into_any_element()
                        } else {
                            div()
                                .id("sidebar-signin")
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(theme::radius_full())
                                .bg(theme::primary_blue())
                                .hover(|s| s.bg(theme::primary_blue_hover()))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _ev, _window, cx| {
                                    this.navigate(Route::Auth, cx);
                                }))
                                .child("Sign in")
                                .into_any_element()
                        }),
                ),
        )
}

fn nav_item(
    id: &'static str,
    icon_name: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let icon_col = if active {
        theme::heading()
    } else {
        theme::muted()
    };

    div()
        .id(id)
        .px(px(12.0))
        .py(px(9.0))
        .rounded(theme::radius_lg())
        .bg(if active {
            rgba(0xffffff14).into()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(rgba(0xffffff0c)).text_color(theme::heading()))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(13.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if active {
            theme::heading()
        } else {
            theme::muted()
        })
        .on_click(on_click)
        .child(ui_icon(icon_name, 15.0, icon_col))
        .child(label)
}
