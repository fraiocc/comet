use gpui::{Context, FontWeight, Hsla, SharedString, div, prelude::*, px, rgba};

use crate::animations;
use crate::components::{
    ButtonSize, ButtonVariant, button, button_with_icon, card, inset_panel, section_header, ui_icon,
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
    let merged = app.merged_history();
    let recent_publishes = merged.len();
    let latest_tag = merged.first().map(|r| r.tag.clone());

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

    let recent_items: Vec<_> = merged.into_iter().take(5).collect();

    let github_username = app.account.as_ref().and_then(|a| a.github_username.clone());
    let has_github = github_username.is_some()
        || app.account.as_ref().is_some_and(|a| a.has_github_token)
        || app.github_token.is_some();
    let can_unlink_github = app.account.as_ref().is_some_and(|a| a.has_password);

    let header = div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(16.0))
        .child(section_header(
            "Workspace",
            Some(SharedString::from(
                "Repositories and publishing targets synced with Comet.",
            )),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    button_with_icon(
                        "overview-refresh-btn",
                        "refresh",
                        if app.workspace_loading {
                            "Syncing..."
                        } else {
                            "Sync"
                        },
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        app.workspace_loading,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.refresh_workspace(cx);
                    })),
                )
                .child(
                    button_with_icon(
                        "overview-cli-tokens-btn",
                        "key",
                        "CLI Tokens",
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.open_cli_tokens_modal(cx);
                    })),
                )
                .child(
                    button_with_icon(
                        "overview-new-proj-btn",
                        "plus",
                        "New Project",
                        ButtonVariant::Secondary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.open_new_project_modal(cx);
                    })),
                )
                .child(
                    button_with_icon(
                        "overview-publish-btn",
                        "rocket",
                        "Publish Release",
                        ButtonVariant::Primary,
                        ButtonSize::Md,
                        false,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.navigate(Route::Publish, cx);
                    })),
                ),
        );

    let stats_row = animations::fade_up_delayed(
        div()
            .flex()
            .gap(px(14.0))
            .child(stat_card(
                "Projects",
                total_projects.to_string(),
                "folder",
                theme::subtle(),
                None,
                false,
            ))
            .child(stat_card(
                "Active Targets",
                active_targets.to_string(),
                "check",
                theme::success(),
                None,
                active_targets > 0,
            ))
            .child(stat_card(
                "Recent Publishes",
                recent_publishes.to_string(),
                "terminal",
                theme::accent(),
                latest_tag,
                false,
            )),
        ("overview-stats", app.route_transition_seq),
        320,
        55,
        12.0,
    );

    let projects_section =
        animations::fade_up_delayed(
            div()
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
                                .flex()
                                .items_center()
                                .gap(px(9.0))
                                .child(
                                    div()
                                        .text_size(px(15.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::heading())
                                        .child("Projects"),
                                )
                                .child(
                                    div()
                                        .px(px(9.0))
                                        .py(px(2.0))
                                        .rounded(theme::radius_full())
                                        .bg(theme::surface())
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::muted())
                                        .child(total_projects.to_string()),
                                ),
                        )
                        .when(total_projects > 2 || !query.is_empty(), |el| {
                            el.child(div().w(px(260.0)).child(app.overview_search.clone()))
                        }),
                )
                .child(if filtered_projects.is_empty() {
                    card()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.0))
                        .py(px(40.0))
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child(if total_projects == 0 {
                                    "No projects yet"
                                } else {
                                    "No matching projects"
                                }),
                        )
                        .child(div().text_size(px(13.0)).text_color(theme::muted()).child(
                            "Import your first GitHub repository to start publishing releases.",
                        ))
                        .when(total_projects == 0, |el| {
                            el.child(
                                div().mt(px(6.0)).child(
                                    button_with_icon(
                                        "overview-empty-new-proj",
                                        "plus",
                                        "New Project",
                                        ButtonVariant::Primary,
                                        ButtonSize::Md,
                                        false,
                                    )
                                    .on_click(cx.listener(
                                        |this, _ev, _window, cx| {
                                            this.open_new_project_modal(cx);
                                        },
                                    )),
                                ),
                            )
                        })
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(14.0))
                        .children(filtered_projects.into_iter().map(|project| {
                            let repo = project.repo_full_name.clone();
                            let repo_for_pub = repo.clone();
                            let initial = project
                                .display_name
                                .chars()
                                .next()
                                .unwrap_or('C')
                                .to_uppercase()
                                .to_string();
                            let card_id = SharedString::from(format!("proj-card-{}", project.id));
                            let pub_id = SharedString::from(format!("proj-pub-{}", project.id));

                            div()
                                .id(card_id)
                                .flex_1()
                                .min_w(px(310.0))
                                .max_w(px(540.0))
                                .bg(theme::surface())
                                .border_1()
                                .border_color(theme::border_card())
                                .hover(|s| {
                                    s.bg(theme::surface_hover_card())
                                        .border_color(theme::border_card_hover())
                                })
                                .rounded(theme::radius_xl())
                                .p(px(20.0))
                                .cursor_pointer()
                                .flex()
                                .flex_col()
                                .justify_between()
                                .gap(px(18.0))
                                .on_click(cx.listener(move |this, _ev, _window, cx| {
                                    this.open_project(repo.clone(), cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_start()
                                        .justify_between()
                                        .gap(px(12.0))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(12.0))
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .w(px(40.0))
                                                        .h(px(40.0))
                                                        .flex_shrink_0()
                                                        .rounded(theme::radius_lg())
                                                        .bg(theme::accent_soft())
                                                        .text_color(theme::accent())
                                                        .text_size(px(15.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(initial),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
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
                                                ),
                                        )
                                        .child(div().mt(px(4.0)).child(ui_icon(
                                            "arrow-right",
                                            15.0,
                                            theme::subtle(),
                                        ))),
                                )
                                .child(
                                    div()
                                        .pt(px(12.0))
                                        .border_t_1()
                                        .border_color(theme::border_subtle())
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .gap(px(10.0))
                                                .children(project.targets.iter().map(|t| {
                                                    let label = t.kind.to_string();
                                                    let dot_col = if t.enabled {
                                                        theme::success()
                                                    } else {
                                                        theme::subtle()
                                                    };
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(5.0))
                                                        .child(
                                                            div()
                                                                .w(px(6.0))
                                                                .h(px(6.0))
                                                                .rounded(theme::radius_full())
                                                                .bg(dot_col),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(11.5))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(theme::text())
                                                                .child(SharedString::from(label)),
                                                        )
                                                }))
                                                .when(project.targets.is_empty(), |el| {
                                                    el.child(
                                                        div()
                                                            .text_size(px(11.5))
                                                            .text_color(theme::subtle())
                                                            .child("0 active targets"),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(10.0))
                                                .child(
                                                    div()
                                                        .text_size(px(11.0))
                                                        .text_color(theme::subtle())
                                                        .child(SharedString::from(
                                                            project.asset_pattern.clone(),
                                                        )),
                                                )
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
                                                            this.open_publish_for(
                                                                repo_for_pub.clone(),
                                                                None,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                                ),
                                        ),
                                )
                        }))
                        .into_any_element()
                }),
            ("overview-projects", app.route_transition_seq),
            340,
            115,
            12.0,
        );

    let activity_section = animations::fade_up_delayed(
        card()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::heading())
                                    .child("Recent Publishes"),
                            )
                            .when(recent_publishes > 0, |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme::subtle())
                                        .child(recent_publishes.to_string()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("overview-view-history")
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::accent())
                            .hover(|s| s.text_color(theme::accent_bright()))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _ev, _window, cx| {
                                this.navigate(Route::Tools(ToolTab::History), cx);
                            }))
                            .child("View All History"),
                    ),
            )
            .child(if recent_items.is_empty() {
                inset_panel()
                    .py(px(22.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::muted())
                            .child("Publishes from Comet Desktop or CLI will appear here."),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(recent_items.into_iter().map(|rec| {
                        inset_panel()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(5.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .text_size(px(13.5))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::heading())
                                                    .truncate()
                                                    .child(SharedString::from(rec.repo.clone())),
                                            )
                                            .child(
                                                div()
                                                    .px(px(7.0))
                                                    .py(px(2.0))
                                                    .rounded(theme::radius_sm())
                                                    .bg(theme::accent_soft())
                                                    .text_size(px(11.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::accent())
                                                    .child(SharedString::from(rec.tag.clone())),
                                            )
                                            .child(
                                                div()
                                                    .px(px(7.0))
                                                    .py(px(1.5))
                                                    .rounded(theme::radius_full())
                                                    .bg(rgba(0xffffff0f))
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme::muted())
                                                    .child(SharedString::from(
                                                        rec.source_label.clone(),
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(6.0))
                                            .children(rec.results.iter().map(|res| {
                                                let ok = res.status == "success";
                                                div()
                                                    .px(px(7.0))
                                                    .py(px(2.0))
                                                    .rounded(theme::radius_sm())
                                                    .bg(if ok {
                                                        theme::success_bg()
                                                    } else {
                                                        theme::danger_bg()
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(4.0))
                                                    .when(ok, |el| {
                                                        el.child(ui_icon(
                                                            "check",
                                                            10.0,
                                                            theme::success(),
                                                        ))
                                                    })
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(if ok {
                                                                theme::success()
                                                            } else {
                                                                theme::danger()
                                                            })
                                                            .child(SharedString::from(
                                                                res.kind.clone(),
                                                            )),
                                                    )
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme::subtle())
                                            .child(SharedString::from(rec.asset.clone())),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(theme::subtle())
                                            .child(SharedString::from(rec.time_label.clone())),
                                    ),
                            )
                    }))
                    .into_any_element()
            }),
        ("overview-activity", app.route_transition_seq),
        360,
        175,
        12.0,
    );

    let github_section = animations::fade_up_delayed(
        card()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .min_w_0()
                    .child(
                        div()
                            .w(px(36.0))
                            .h(px(36.0))
                            .flex_shrink_0()
                            .rounded(theme::radius_lg())
                            .bg(rgba(0xffffff0a))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(ui_icon("github", 17.0, theme::heading())),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme::heading())
                                            .child("GitHub Account"),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(theme::radius_full())
                                            .bg(if has_github {
                                                theme::success_bg()
                                            } else {
                                                rgba(0xffffff0f).into()
                                            })
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(if has_github {
                                                theme::success()
                                            } else {
                                                theme::muted()
                                            })
                                            .child(if has_github {
                                                "Connected"
                                            } else {
                                                "Not connected"
                                            }),
                                    ),
                            )
                            .child(div().text_size(px(12.0)).text_color(theme::muted()).child(
                                if let Some(gh_user) = github_username {
                                    SharedString::from(format!(
                                        "Linked as @{gh_user} for repository imports and releases."
                                    ))
                                } else if has_github {
                                    SharedString::from(
                                        "Connected for repository imports and release fetching.",
                                    )
                                } else {
                                    SharedString::from(
                                        "Connect GitHub to import repositories and fetch releases automatically.",
                                    )
                                },
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .flex_shrink_0()
                    .when(has_github && can_unlink_github, |el| {
                        el.child(
                            button(
                                "overview-gh-unlink",
                                if app.unlinking_github {
                                    "Disconnecting..."
                                } else {
                                    "Disconnect"
                                },
                                ButtonVariant::Danger,
                                ButtonSize::Sm,
                                app.unlinking_github,
                            )
                            .on_click(cx.listener(|this, _ev, _window, cx| {
                                this.unlink_github(cx);
                            })),
                        )
                    })
                    .child(
                        button_with_icon(
                            "overview-gh-connect",
                            "github",
                            if has_github {
                                "Reconnect"
                            } else {
                                "Connect GitHub"
                            },
                            if has_github {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Primary
                            },
                            ButtonSize::Sm,
                            false,
                        )
                        .on_click(cx.listener(|this, _ev, _window, cx| {
                            this.connect_github(cx);
                        })),
                    ),
            ),
        ("overview-github", app.route_transition_seq),
        350,
        145,
        12.0,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(26.0))
        .child(header)
        .child(stats_row)
        .child(projects_section)
        .child(github_section)
        .child(activity_section)
}

fn stat_card(
    label: &'static str,
    value: String,
    icon_name: &'static str,
    icon_color: Hsla,
    tag_pill: Option<String>,
    show_live_dot: bool,
) -> impl IntoElement {
    card()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::muted())
                        .child(label),
                )
                .child(ui_icon(icon_name, 15.0, icon_color)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .child(
                    div()
                        .text_size(px(26.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child(SharedString::from(value)),
                )
                .when(show_live_dot, |el| {
                    el.child(
                        div()
                            .w(px(8.0))
                            .h(px(8.0))
                            .rounded(theme::radius_full())
                            .bg(theme::success()),
                    )
                })
                .when_some(tag_pill, |el, tag| {
                    el.child(
                        div()
                            .px(px(7.0))
                            .py(px(2.0))
                            .rounded(theme::radius_sm())
                            .bg(theme::accent_soft())
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::accent())
                            .child(SharedString::from(tag)),
                    )
                }),
        )
}
