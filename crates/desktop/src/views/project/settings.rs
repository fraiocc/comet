use comet_core::ProjectConfig;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{BadgeTone, ButtonSize, ButtonVariant, badge, button, card, inset_panel};
use crate::modals::ActiveModal;
use crate::state::CometApp;
use crate::theme;

use super::meta_kv;

pub(super) fn render_settings_tab(
    app: &CometApp,
    project: &ProjectConfig,
    cx: &mut Context<CometApp>,
) -> impl IntoElement {
    let badge_url = format!(
        "https://comet.fraio.cc/api/badge/{}",
        project.repo_full_name
    );
    let badge_md = format!("[![Published with Comet]({badge_url})](https://comet.fraio.cc)");
    let badge_md_copy = badge_md.clone();

    let proj_id_save = project.id.clone();
    let proj_id_test = project.id.clone();
    let proj_id_del = project.id.clone();
    let proj_name_del = project.display_name.clone();
    let proj_repo_del = project.repo_full_name.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            card()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("Project Settings"),
                        )
                        .child(badge(project.repo_full_name.clone(), BadgeTone::Neutral)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(14.0))
                        .child(settings_field(
                            "Display Name",
                            app.settings_display_name_input.clone(),
                        ))
                        .child(settings_field(
                            "Asset Pattern",
                            app.settings_asset_pattern_input.clone(),
                        )),
                )
                .child(settings_field(
                    "Default Changelog",
                    app.settings_default_changelog_input.clone(),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::muted())
                                .child("Discord Webhook URL"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().flex_1().child(app.settings_webhook_url_input.clone()))
                                .child(
                                    button(
                                        "settings-test-webhook",
                                        if app.testing_webhook {
                                            "Sending..."
                                        } else {
                                            "Send Test"
                                        },
                                        ButtonVariant::Secondary,
                                        ButtonSize::Md,
                                        app.testing_webhook,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _ev, _window, cx| {
                                            this.send_test_webhook(proj_id_test.clone(), cx);
                                        },
                                    )),
                                ),
                        ),
                )
                .child(
                    div()
                        .pt(px(4.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(meta_kv("Project ID", &project.id))
                        .child(
                            button(
                                "settings-save-btn",
                                if app.saving_project_settings {
                                    "Saving..."
                                } else {
                                    "Save Changes"
                                },
                                ButtonVariant::Primary,
                                ButtonSize::Md,
                                app.saving_project_settings,
                            )
                            .on_click(cx.listener(
                                move |this, _ev, _window, cx| {
                                    this.save_project_settings(proj_id_save.clone(), cx);
                                },
                            )),
                        ),
                ),
        )
        .child(
            card()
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
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::heading())
                                .child("README Status Badge"),
                        )
                        .child(
                            button(
                                "copy-badge-md",
                                "Copy Markdown",
                                ButtonVariant::Secondary,
                                ButtonSize::Sm,
                                false,
                            )
                            .on_click(cx.listener(
                                move |this, _ev, _window, cx| {
                                    this.copy_to_clipboard(
                                        badge_md_copy.clone(),
                                        "badge Markdown",
                                        cx,
                                    );
                                },
                            )),
                        ),
                )
                .child(
                    inset_panel().child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::accent())
                            .child(SharedString::from(badge_md)),
                    ),
                ),
        )
        .child(
            card()
                .border_color(theme::danger_border())
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::danger())
                                .child("Danger Zone"),
                        )
                        .child(div().text_size(px(12.5)).text_color(theme::muted()).child(
                            "Delete this project and all of its publishing targets permanently.",
                        )),
                )
                .child(
                    button(
                        "settings-delete-project",
                        "Delete Project",
                        ButtonVariant::Danger,
                        ButtonSize::Sm,
                        false,
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.active_modal = Some(ActiveModal::ConfirmDeleteProject {
                            project_id: proj_id_del.clone(),
                            display_name: proj_name_del.clone(),
                            repo_full_name: proj_repo_del.clone(),
                        });
                        cx.notify();
                    })),
                ),
        )
}

fn settings_field(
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
