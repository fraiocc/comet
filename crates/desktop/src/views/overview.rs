use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::animations;
use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel, section_header,
    target_badge,
};
use crate::route::{Route, ToolTab};
use crate::state::CometApp;
use crate::theme;

pub fn render_overview(app: &CometApp, cx: &mut Context<CometApp>) -> impl IntoElement {
    let total_projects = app.projects.len();
    let active_targets: usize = app
        .projects
        .iter()
        .flat_map(|p| p.targets.iter())
        .filter(|t| t.enabled)
        .count();
    let total_targets: usize = app.projects.iter().map(|p| p.targets.len()).sum();
    let recent_publishes = app.history_records.len();

    let query = app
        .overview_search
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();

    let filtered_projects: Vec<_> = app
        .projects
        .iter()
        .filter(|p| {
            query.is_empty()
                || p.display_name.to_ascii_lowercase().contains(&query)
                || p.repo_full_name.to_ascii_lowercase().contains(&query)
        })
        .cloned()
        .collect();

    let recent_items: Vec<_> = app.history_records.iter().take(5).cloned().collect();

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(section_header(
            "Overview",
            Some(SharedString::from(
                "Manage repositories, publishing targets, and recent release activity.",
            )),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    button(
                        "overview-refresh-btn",
                        if app.workspace_loading {
                            "Syncing..."
                        } else {
                            "Sync"
                        },
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        app.workspace_loading,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.refresh_workspace(cx);
                    })),
                )
                .child(
                    button(
                        "overview-new-proj-btn",
                        "+ New Project",
                        ButtonVariant::Secondary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.open_new_project_modal(cx);
                    })),
                )
                .child(
                    button(
                        "overview-publish-btn",
                        "Publish Release",
                        ButtonVariant::Primary,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Publish, cx);
                    })),
                ),
        );

    let stats_row = animations::fade_up(
        div()
            .flex()
            .gap(px(14.0))
            .child(stat_card(
                "Projects",
                total_projects.to_string(),
                "Connected GitHub repositories",
                theme::accent(),
            ))
            .child(stat_card(
                "Active Targets",
                format!("{active_targets} / {total_targets}"),
                "Modrinth, Hangar & CurseForge",
                theme::success(),
            ))
            .child(stat_card(
                "Local Publishes",
                recent_publishes.to_string(),
                "Recorded in ~/.comet/history.json",
                theme::accent_indigo(),
            )),
        "overview-stats",
        380,
        10.0,
    );

    let projects_section = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.0))
                .child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("Projects"),
                )
                .child(div().w(px(300.0)).child(app.overview_search.clone())),
        )
        .child(if filtered_projects.is_empty() {
            card()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .py(px(32.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text())
                        .child(if total_projects == 0 {
                            "No projects connected yet"
                        } else {
                            "No matching projects"
                        }),
                )
                .child(
                    div().text_size(px(12.5)).text_color(theme::muted()).child(
                        "Create a project above or configure repositories on comet.fraio.cc.",
                    ),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_wrap()
                .gap(px(14.0))
                .children(filtered_projects.into_iter().map(|project| {
                    let repo = project.repo_full_name.clone();
                    let repo_for_pub = repo.clone();
                    let enabled_count = project.targets.iter().filter(|t| t.enabled).count();
                    let total_t = project.targets.len();
                    let card_id = SharedString::from(format!("proj-card-{}", project.id));
                    let pub_id = SharedString::from(format!("proj-pub-{}", project.id));

                    div()
                        .id(card_id)
                        .w(px(310.0))
                        .bg(theme::surface())
                        .border_1()
                        .border_color(theme::border_card())
                        .hover(|s| {
                            s.bg(theme::surface_hover_card())
                                .border_color(theme::border_card_hover())
                        })
                        .rounded(theme::radius_xl())
                        .p(px(18.0))
                        .cursor_pointer()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                            this.open_project(repo.clone(), cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_size(px(15.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme::heading())
                                                .truncate()
                                                .child(SharedString::from(
                                                    project.display_name.clone(),
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(theme::muted())
                                                .truncate()
                                                .child(SharedString::from(
                                                    project.repo_full_name.clone(),
                                                )),
                                        ),
                                )
                                .child(badge(
                                    format!("{enabled_count}/{total_t} active"),
                                    if enabled_count > 0 {
                                        BadgeTone::Success
                                    } else {
                                        BadgeTone::Neutral
                                    },
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(6.0))
                                .children(project.targets.iter().map(|t| target_badge(t.kind))),
                        )
                        .child(
                            div()
                                .pt(px(6.0))
                                .border_t_1()
                                .border_color(theme::border_subtle())
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(div().text_size(px(11.5)).text_color(theme::subtle()).child(
                                    SharedString::from(format!(
                                        "Pattern: {}",
                                        project.asset_pattern
                                    )),
                                ))
                                .child(
                                    button(
                                        pub_id,
                                        "Publish",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Sm,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            cx.stop_propagation();
                                            this.open_publish_for(repo_for_pub.clone(), None, cx);
                                        },
                                    )),
                                ),
                        )
                }))
                .into_any_element()
        });

    let activity_section = card()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child("Recent Local Activity"),
                )
                .child(
                    button(
                        "overview-all-history",
                        "View All History",
                        ButtonVariant::Ghost,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Tools(ToolTab::History), cx);
                    })),
                ),
        )
        .child(if recent_items.is_empty() {
            div()
                .py(px(12.0))
                .text_size(px(13.0))
                .text_color(theme::muted())
                .child("No local publish runs recorded yet.")
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(recent_items.into_iter().map(|rec| {
                    let ok_count = rec.results.iter().filter(|r| r.status == "success").count();
                    let fail_count = rec.results.iter().filter(|r| r.status != "success").count();
                    inset_panel()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::heading())
                                        .child(SharedString::from(format!(
                                            "{}  •  {}",
                                            rec.repo, rec.tag
                                        ))),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::muted())
                                        .child(SharedString::from(rec.asset)),
                                ),
                        )
                        .child(badge(
                            if fail_count == 0 {
                                format!("{ok_count} succeeded")
                            } else {
                                format!("{ok_count} ok / {fail_count} failed")
                            },
                            if fail_count == 0 {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Danger
                            },
                        ))
                }))
                .into_any_element()
        });

    animations::fade_up(
        div()
            .flex()
            .flex_col()
            .gap(px(22.0))
            .child(header)
            .child(stats_row)
            .child(projects_section)
            .child(activity_section),
        "overview-view",
        280,
        8.0,
    )
}

fn stat_card(
    label: &'static str,
    value: String,
    subtitle: &'static str,
    accent: gpui::Hsla,
) -> gpui::Div {
    card()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::muted())
                .child(label),
        )
        .child(
            div()
                .text_size(px(26.0))
                .font_weight(FontWeight::BOLD)
                .text_color(accent)
                .child(SharedString::from(value)),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(theme::subtle())
                .child(subtitle),
        )
}
