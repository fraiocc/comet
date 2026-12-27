use comet_core::ProjectConfig;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, card};
use crate::state::{CometApp, format_bytes};
use crate::theme;

pub(super) fn render_releases_tab(
    app: &CometApp,
    project: &ProjectConfig,
    cx: &mut Context<CometApp>,
) -> impl IntoElement {
    let loading = app.loading_releases_for.as_deref() == Some(project.repo_full_name.as_str());
    let releases = app.project_releases.get(&project.repo_full_name);

    if loading && releases.is_none() {
        return card()
            .child(
                div()
                    .text_size(px(13.5))
                    .text_color(theme::muted())
                    .child("Fetching GitHub releases..."),
            )
            .into_any_element();
    }

    let Some(list) = releases else {
        return card()
            .child(
                div()
                    .text_size(px(13.5))
                    .text_color(theme::muted())
                    .child("Click Refresh Releases to load GitHub releases."),
            )
            .into_any_element();
    };

    if list.is_empty() {
        return card()
            .child(
                div()
                    .text_size(px(13.5))
                    .text_color(theme::muted())
                    .child("No GitHub releases found for this repository."),
            )
            .into_any_element();
    }

    let repo = project.repo_full_name.clone();
    div()
        .id("project-releases-scroll")
        .max_h(px(560.0))
        .overflow_y_scroll()
        .track_scroll(app.releases_scroll.handle())
        .on_scroll(app.releases_scroll.wheel_handler())
        .flex()
        .flex_col()
        .gap(px(10.0))
        .children(list.iter().enumerate().map(|(idx, rel)| {
            let repo_c = repo.clone();
            let tag_c = rel.tag_name.clone();
            let btn_id = SharedString::from(format!("rel-pub-{idx}"));

            card()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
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
                                        .child(SharedString::from(if rel.name.is_empty() {
                                            rel.tag_name.clone()
                                        } else {
                                            rel.name.clone()
                                        })),
                                )
                                .child(badge(rel.tag_name.clone(), BadgeTone::Accent))
                                .when(rel.prerelease, |el| {
                                    el.child(badge("Prerelease", BadgeTone::Warning))
                                })
                                .when(rel.draft, |el| el.child(badge("Draft", BadgeTone::Neutral))),
                        )
                        .child(
                            button(
                                btn_id,
                                "Publish This Release",
                                ButtonVariant::Primary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(
                                move |this, _ev, _window, cx| {
                                    this.open_publish_for(repo_c.clone(), Some(tag_c.clone()), cx);
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(rel.assets.iter().map(|asset| {
                            badge(
                                format!("{} ({})", asset.name, format_bytes(asset.size)),
                                BadgeTone::Neutral,
                            )
                        })),
                )
        }))
        .into_any_element()
}

pub(super) fn render_history_tab(app: &CometApp, project: &ProjectConfig) -> impl IntoElement {
    let items: Vec<_> = app
        .merged_history()
        .into_iter()
        .filter(|r| r.repo.eq_ignore_ascii_case(&project.repo_full_name))
        .collect();

    if items.is_empty() {
        return card()
            .child(
                div()
                    .text_size(px(13.5))
                    .text_color(theme::muted())
                    .child("No publish records for this repository yet."),
            )
            .into_any_element();
    }

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .children(items.into_iter().map(|rec| {
            card()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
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
                                        .child(SharedString::from(format!(
                                            "{} — {}",
                                            rec.tag, rec.asset
                                        ))),
                                )
                                .child(badge(rec.source_label, BadgeTone::Neutral)),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme::subtle())
                                .child(SharedString::from(rec.time_label)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(rec.results.iter().map(|r| {
                            let ok = r.status == "success";
                            badge(
                                format!("{} ({}): {}", r.kind, r.external_project_id, r.status),
                                if ok {
                                    BadgeTone::Success
                                } else {
                                    BadgeTone::Danger
                                },
                            )
                        })),
                )
        }))
        .into_any_element()
}
