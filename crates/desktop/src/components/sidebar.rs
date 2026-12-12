use comet_core::ProjectConfig;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, relative};

use crate::components::status_dot;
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
        .map(|u| format!("@{}", u.username))
        .unwrap_or_else(|| "@local".to_string());
    let display_name = app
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
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(nav_item(
                    "nav-overview",
                    "Overview",
                    matches!(active_route, Route::Overview),
                    cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Overview, cx);
                    }),
                ))
                .child(nav_item(
                    "nav-publish",
                    "Publish",
                    matches!(active_route, Route::Publish),
                    cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Publish, cx);
                    }),
                ))
                .child(nav_item(
                    "nav-tools",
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
                .pt(px(8.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::subtle())
                                .child("PROJECTS"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(theme::subtle())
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
                            let has_enabled = project.targets.iter().any(|t| t.enabled);
                            let display_name = SharedString::from(project.display_name.clone());
                            let id = SharedString::from(format!("sidebar-proj-{}", project.id));

                            div()
                                .id(id)
                                .px(px(10.0))
                                .py(px(8.0))
                                .rounded(theme::radius_lg())
                                .bg(if is_active {
                                    theme::surface_2()
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(theme::surface_hover()))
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
                                                .text_size(px(11.5))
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
                                                .text_color(if is_active {
                                                    theme::heading()
                                                } else {
                                                    theme::text()
                                                })
                                                .truncate()
                                                .child(display_name),
                                        ),
                                )
                                .child(status_dot(
                                    SharedString::from(format!("proj-dot-{}", project.id)),
                                    if has_enabled {
                                        theme::success()
                                    } else {
                                        theme::subtle()
                                    },
                                    false,
                                ))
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
                        .p(px(11.0))
                        .rounded(theme::radius_lg())
                        .bg(theme::surface())
                        .border_1()
                        .border_color(if updating {
                            theme::accent()
                        } else {
                            theme::border_card()
                        })
                        .flex()
                        .flex_col()
                        .gap(px(9.0))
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
                                        .gap(px(8.0))
                                        .min_w_0()
                                        .child(status_dot(
                                            "sidebar-update-dot",
                                            theme::accent(),
                                            true,
                                        ))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(theme::heading())
                                                        .truncate()
                                                        .child(SharedString::from(if updating {
                                                            format!("Updating v{version}")
                                                        } else {
                                                            format!("Update v{version}")
                                                        })),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(theme::muted())
                                                        .truncate()
                                                        .child(SharedString::from(detail)),
                                                ),
                                        ),
                                )
                                .child(if updating {
                                    div()
                                        .px(px(7.0))
                                        .py(px(2.0))
                                        .rounded(theme::radius_full())
                                        .bg(theme::accent_soft())
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::accent_bright())
                                        .child(SharedString::from(pct_label))
                                        .into_any_element()
                                } else {
                                    div()
                                        .id("sidebar-update-btn")
                                        .px(px(10.0))
                                        .py(px(5.0))
                                        .rounded(theme::radius_full())
                                        .bg(theme::primary_blue())
                                        .hover(|s| s.bg(theme::primary_blue_hover()))
                                        .cursor_pointer()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::heading())
                                        .on_click(cx.listener(|this, _ev, _window, cx| {
                                            this.install_available_update(cx);
                                        }))
                                        .child("Install")
                                        .into_any_element()
                                }),
                        )
                        .when(updating, |card| {
                            card.child(
                                div()
                                    .w_full()
                                    .h(px(4.0))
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
                        .p(px(10.0))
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
                                .flex_col()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::heading())
                                        .truncate()
                                        .child(display_name),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::muted())
                                        .truncate()
                                        .child(username),
                                ),
                        )
                        .child(if app.account.is_some() {
                            div()
                                .id("sidebar-signout")
                                .px(px(9.0))
                                .py(px(5.0))
                                .rounded(theme::radius_sm())
                                .bg(theme::surface_2())
                                .hover(|s| s.bg(theme::danger_bg()).text_color(theme::danger()))
                                .text_size(px(11.5))
                                .text_color(theme::muted())
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _ev, _window, cx| {
                                    this.sign_out(cx);
                                }))
                                .child("Sign out")
                        } else {
                            div()
                                .id("sidebar-signin")
                                .px(px(9.0))
                                .py(px(5.0))
                                .rounded(theme::radius_sm())
                                .bg(theme::accent_soft())
                                .hover(|s| s.bg(theme::primary_blue()).text_color(theme::heading()))
                                .text_size(px(11.5))
                                .text_color(theme::accent())
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _ev, _window, cx| {
                                    this.navigate(Route::Auth, cx);
                                }))
                                .child("Sign in")
                        }),
                ),
        )
}

fn nav_item(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(9.0))
        .rounded(theme::radius_lg())
        .bg(if active {
            theme::surface_2()
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if active {
            theme::border_subtle()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(theme::surface_hover()))
        .cursor_pointer()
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
        .child(label)
}
