use comet_core::TargetKind;
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px};

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Accent,
    Success,
    Danger,
    Warning,
    Neutral,
}

pub fn badge(label: impl Into<SharedString>, tone: BadgeTone) -> Div {
    let (bg, fg) = match tone {
        BadgeTone::Accent => (theme::accent_soft(), theme::accent()),
        BadgeTone::Success => (theme::success_bg(), theme::success()),
        BadgeTone::Danger => (theme::danger_bg(), theme::danger()),
        BadgeTone::Warning => (theme::warning_bg(), theme::warning()),
        BadgeTone::Neutral => (theme::surface_2(), theme::muted()),
    };

    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(theme::radius_sm())
        .bg(bg)
        .text_color(fg)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
}

pub fn target_badge(kind: TargetKind) -> Div {
    let (label, tone) = match kind {
        TargetKind::Modrinth => ("Modrinth", BadgeTone::Success),
        TargetKind::Hangar => ("Hangar", BadgeTone::Accent),
        TargetKind::CurseForge => ("CurseForge", BadgeTone::Warning),
    };
    badge(label, tone)
}
