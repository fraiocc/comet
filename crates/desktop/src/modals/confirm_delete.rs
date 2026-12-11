use comet_core::TargetKind;
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px};

use crate::components::{
    ButtonSize, ButtonVariant, ModalTone, button, inset_panel, modal_overlay, target_badge,
};
use crate::state::CometApp;
use crate::theme;

pub fn render_confirm_delete_target(
    project_id: String,
    target_id: String,
    kind: TargetKind,
    external_project_id: String,
    cx: &mut Context<CometApp>,
) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .text_size(px(13.5))
                .text_color(theme::text())
                .child("Remove this publishing target from the project? You will have 3 seconds to undo before it is permanently deleted."),
        )
        .child(
            inset_panel()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(target_badge(kind))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child(SharedString::from(external_project_id)),
                ),
        )
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            button(
                "cancel-del-target",
                "Cancel",
                ButtonVariant::Secondary,
                ButtonSize::Sm,
                false,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.close_active_modal(cx);
            })),
        )
        .child(
            button(
                "confirm-del-target",
                "Delete Target",
                ButtonVariant::Danger,
                ButtonSize::Sm,
                false,
            )
            .on_click(cx.listener(move |this, _ev, _window, cx| {
                this.begin_delete_target_with_undo(project_id.clone(), target_id.clone(), cx);
            })),
        )
        .into_any_element();

    modal_overlay(
        "confirm-delete-target",
        "Delete Target",
        Some(SharedString::from(
            "This removes the target and its stored API token.",
        )),
        ModalTone::Danger,
        460.0,
        None,
        body,
        Some(footer),
        cx.listener(|this, _ev, _window, cx| {
            this.close_active_modal(cx);
        }),
    )
}

pub fn render_confirm_delete_project(
    app: &CometApp,
    project_id: String,
    display_name: String,
    repo_full_name: String,
    cx: &mut Context<CometApp>,
) -> AnyElement {
    let deleting = app.deleting_project;

    let body = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .text_size(px(13.5))
                .text_color(theme::text())
                .child("Permanently delete this project and all of its publishing targets? This action cannot be undone."),
        )
        .child(
            inset_panel()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::heading())
                        .child(SharedString::from(display_name)),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::muted())
                        .child(SharedString::from(repo_full_name)),
                ),
        )
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            button(
                "cancel-del-project",
                "Cancel",
                ButtonVariant::Secondary,
                ButtonSize::Sm,
                deleting,
            )
            .on_click(cx.listener(|this, _ev, _window, cx| {
                this.close_active_modal(cx);
            })),
        )
        .child(
            button(
                "confirm-del-project",
                if deleting {
                    "Deleting..."
                } else {
                    "Delete Project"
                },
                ButtonVariant::Danger,
                ButtonSize::Sm,
                deleting,
            )
            .on_click(cx.listener(move |this, _ev, _window, cx| {
                this.confirm_delete_project(project_id.clone(), cx);
            })),
        )
        .into_any_element();

    modal_overlay(
        "confirm-delete-project",
        "Delete Project",
        Some(SharedString::from(
            "Danger Zone — removes project configuration and targets.",
        )),
        ModalTone::Danger,
        480.0,
        None,
        body,
        Some(footer),
        cx.listener(|this, _ev, _window, cx| {
            if !this.deleting_project {
                this.close_active_modal(cx);
            }
        }),
    )
}
