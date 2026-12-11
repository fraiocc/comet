use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{
    BadgeTone, ButtonSize, ButtonVariant, ModalTone, badge, button, inset_panel, modal_overlay,
};
use crate::state::CometApp;
use crate::theme;

pub fn render_new_project_modal(app: &CometApp, cx: &mut Context<CometApp>) -> AnyElement {
    let search = app
        .new_repo_search_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let selected_repo = app.new_repo_input.read(cx).value().trim().to_string();

    let filtered_repos: Vec<_> = app
        .github_repos
        .iter()
        .filter(|r| {
            search.is_empty()
                || r.full_name.to_ascii_lowercase().contains(&search)
                || r.description
                    .as_deref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(&search))
        })
        .cloned()
        .collect();

    let repo_picker = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::heading())
                        .child("Your GitHub Repositories"),
                )
                .child(
                    button(
                        "reload-gh-repos",
                        if app.loading_github_repos {
                            "Loading..."
                        } else {
                            "Reload Repos"
                        },
                        ButtonVariant::Ghost,
                        ButtonSize::Sm,
                        app.loading_github_repos,
                    )
                    .on_click(cx.listener(|this, _ev, _window, cx| {
                        this.load_github_repos(cx);
                    })),
                ),
        )
        .child(app.new_repo_search_input.clone())
        .when_some(app.github_repos_error.as_ref(), |el, err| {
            el.child(
                div()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(theme::radius_md())
                    .bg(theme::danger_bg())
                    .text_size(px(12.0))
                    .text_color(theme::danger())
                    .child(SharedString::from(err.clone())),
            )
        })
        .child(if app.loading_github_repos && app.github_repos.is_empty() {
            inset_panel()
                .py(px(20.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme::muted())
                        .child("Loading your GitHub repositories..."),
                )
                .into_any_element()
        } else if filtered_repos.is_empty() {
            inset_panel()
                .py(px(16.0))
                .flex()
                .justify_center()
                .child(div().text_size(px(12.5)).text_color(theme::muted()).child(
                    if app.github_repos.is_empty() {
                        "No repositories loaded. Enter owner/repo manually below."
                    } else {
                        "No repositories match your search."
                    },
                ))
                .into_any_element()
        } else {
            div()
                .id("new-proj-repo-scroll")
                .max_h(px(210.0))
                .overflow_y_scroll()
                .track_scroll(app.repo_list_scroll.handle())
                .on_scroll(app.repo_list_scroll.wheel_handler())
                .bg(theme::inset_panel())
                .border_1()
                .border_color(theme::border_subtle())
                .rounded(theme::radius_lg())
                .p(px(6.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .children(filtered_repos.into_iter().enumerate().map(|(i, repo)| {
                    let is_selected = selected_repo.eq_ignore_ascii_case(&repo.full_name);
                    let full_name = repo.full_name.clone();
                    let name = repo.name.clone();

                    div()
                        .id(SharedString::from(format!("gh-repo-row-{i}")))
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(theme::radius_md())
                        .bg(if is_selected {
                            theme::accent_soft()
                        } else {
                            gpui::transparent_black()
                        })
                        .border_1()
                        .border_color(if is_selected {
                            theme::accent()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| s.bg(theme::surface_hover()))
                        .cursor_pointer()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .on_click(cx.listener(move |this, _ev, _window, cx| {
                            this.new_repo_input
                                .update(cx, |inp, cx| inp.set_value(full_name.clone(), cx));
                            this.new_name_input
                                .update(cx, |inp, cx| inp.set_value(name.clone(), cx));
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(if is_selected {
                                            theme::accent_bright()
                                        } else {
                                            theme::heading()
                                        })
                                        .truncate()
                                        .child(SharedString::from(repo.full_name.clone())),
                                )
                                .when(repo.private, |el| {
                                    el.child(badge("Private", BadgeTone::Warning))
                                }),
                        )
                        .when_some(
                            repo.description.as_ref().filter(|d| !d.trim().is_empty()),
                            |el, desc| {
                                el.child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::muted())
                                        .truncate()
                                        .child(SharedString::from(desc.clone())),
                                )
                            },
                        )
                }))
                .into_any_element()
        });

    let body = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(repo_picker)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(field_block(
                    "Repository (owner/repo)",
                    app.new_repo_input.clone(),
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(12.0))
                        .child(field_block("Display Name", app.new_name_input.clone()))
                        .child(field_block("Asset Pattern", app.new_pattern_input.clone())),
                ),
        )
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            button(
                "new-proj-cancel",
                "Cancel",
                ButtonVariant::Secondary,
                ButtonSize::Sm,
                app.creating_project,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.close_active_modal(cx);
            })),
        )
        .child(
            button(
                "new-proj-submit",
                if app.creating_project {
                    "Creating..."
                } else {
                    "Create Project"
                },
                ButtonVariant::Primary,
                ButtonSize::Sm,
                app.creating_project,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.create_project(cx);
            })),
        )
        .into_any_element();

    modal_overlay(
        "new-project-modal",
        "Connect GitHub Repository",
        Some(SharedString::from(
            "Pick one of your repositories or type owner/repo manually.",
        )),
        ModalTone::Default,
        600.0,
        Some(&app.modal_scroll),
        body,
        Some(footer),
        cx.listener(|this, _ev, _window, cx| {
            if !this.creating_project {
                this.close_active_modal(cx);
            }
        }),
    )
}

fn field_block(
    label: &'static str,
    input: gpui::Entity<crate::components::TextInput>,
) -> gpui::Div {
    div()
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
        .child(input)
}
