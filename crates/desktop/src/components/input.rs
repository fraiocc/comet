use gpui::{
    ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    SharedString, Window, div, prelude::*, px,
};

use crate::theme;

#[derive(Debug, Clone)]
pub enum InputEvent {
    Change,
    Submit,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    value: String,
    cursor: usize,
    placeholder: SharedString,
    masked: bool,
    selected_all: bool,
}

impl EventEmitter<InputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>, masked: bool) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            value: String::new(),
            cursor: 0,
            placeholder: placeholder.into(),
            masked,
            selected_all: false,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        self.cursor = self.char_len();
        self.selected_all = false;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.value.clear();
        self.cursor = 0;
        self.selected_all = false;
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(i, _)| i)
            .unwrap_or(self.value.len())
    }

    fn insert_str(&mut self, text: &str) {
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
        }
        let byte_idx = self.byte_index(self.cursor);
        self.value.insert_str(byte_idx, text);
        self.cursor += text.chars().count();
    }

    fn delete_prev_char(&mut self) {
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let end = self.byte_index(self.cursor);
        let start = self.byte_index(self.cursor - 1);
        self.value.replace_range(start..end, "");
        self.cursor -= 1;
    }

    fn delete_prev_word(&mut self) {
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let chars: Vec<char> = self.value.chars().collect();
        let mut new_cursor = self.cursor;
        while new_cursor > 0 && chars[new_cursor - 1].is_whitespace() {
            new_cursor -= 1;
        }
        while new_cursor > 0 && !chars[new_cursor - 1].is_whitespace() {
            new_cursor -= 1;
        }
        let start = self.byte_index(new_cursor);
        let end = self.byte_index(self.cursor);
        self.value.replace_range(start..end, "");
        self.cursor = new_cursor;
    }

    fn delete_next_char(&mut self) {
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
            return;
        }
        if self.cursor >= self.char_len() {
            return;
        }
        let start = self.byte_index(self.cursor);
        let end = self.byte_index(self.cursor + 1);
        self.value.replace_range(start..end, "");
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let mods = ev.keystroke.modifiers;
        let ctrl = mods.control || mods.platform;

        if ctrl {
            match key {
                "v" | "V" => {
                    if let Some(item) = cx.read_from_clipboard()
                        && let Some(text) = item.text()
                    {
                        let cleaned = text.replace(['\r', '\n'], "");
                        self.insert_str(&cleaned);
                        cx.emit(InputEvent::Change);
                        cx.notify();
                    }
                    return;
                }
                "c" | "C" => {
                    if !self.value.is_empty() && !self.masked {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    return;
                }
                "a" | "A" => {
                    if !self.value.is_empty() {
                        self.selected_all = true;
                        self.cursor = self.char_len();
                        cx.notify();
                    }
                    return;
                }
                "x" | "X" => {
                    if !self.value.is_empty() && !self.masked {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.value.clear();
                        self.cursor = 0;
                        self.selected_all = false;
                        cx.emit(InputEvent::Change);
                        cx.notify();
                    }
                    return;
                }
                "backspace" => {
                    self.delete_prev_word();
                    cx.emit(InputEvent::Change);
                    cx.notify();
                    return;
                }
                _ => return,
            }
        }

        match key {
            "backspace" => {
                self.delete_prev_char();
                cx.emit(InputEvent::Change);
                cx.notify();
            }
            "delete" => {
                self.delete_next_char();
                cx.emit(InputEvent::Change);
                cx.notify();
            }
            "left" => {
                self.selected_all = false;
                self.cursor = self.cursor.saturating_sub(1);
                cx.notify();
            }
            "right" => {
                self.selected_all = false;
                self.cursor = (self.cursor + 1).min(self.char_len());
                cx.notify();
            }
            "home" => {
                self.selected_all = false;
                self.cursor = 0;
                cx.notify();
            }
            "end" => {
                self.selected_all = false;
                self.cursor = self.char_len();
                cx.notify();
            }
            "enter" => {
                self.selected_all = false;
                cx.emit(InputEvent::Submit);
                cx.notify();
            }
            "escape" => {
                self.selected_all = false;
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char
                    && !ch.chars().all(char::is_control)
                {
                    self.insert_str(ch);
                    cx.emit(InputEvent::Change);
                    cx.notify();
                }
            }
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_focused = self.focus_handle.is_focused(window);
        let is_empty = self.value.is_empty();

        let border_col = if is_focused {
            theme::border_focus()
        } else {
            theme::border_subtle()
        };

        let text_col = if is_empty {
            theme::subtle()
        } else {
            theme::text()
        };

        let focus_handle = self.focus_handle.clone();

        let content = if is_empty {
            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .when(is_focused, |el| {
                    el.child(div().w(px(1.5)).h(px(16.0)).mr(px(1.0)).bg(theme::accent()))
                })
                .child(self.placeholder.clone())
        } else {
            let rendered: String = if self.masked {
                "•".repeat(self.char_len().min(48))
            } else {
                self.value.clone()
            };
            let split_at = self.cursor.min(rendered.chars().count());
            let before: String = rendered.chars().take(split_at).collect();
            let after: String = rendered.chars().skip(split_at).collect();

            div()
                .flex()
                .items_center()
                .w_full()
                .overflow_hidden()
                .when(self.selected_all, |el| {
                    el.bg(theme::accent_soft()).rounded(px(4.0))
                })
                .when(!before.is_empty(), |el| {
                    el.child(SharedString::from(before))
                })
                .when(is_focused, |el| {
                    el.child(div().w(px(1.5)).h(px(16.0)).bg(theme::accent()))
                })
                .when(!after.is_empty(), |el| el.child(SharedString::from(after)))
        };

        div()
            .w_full()
            .min_h(px(38.0))
            .px(px(12.0))
            .py(px(8.0))
            .rounded(theme::radius_md())
            .bg(theme::surface_2())
            .border_1()
            .border_color(border_col)
            .text_size(px(13.5))
            .text_color(text_col)
            .flex()
            .items_center()
            .overflow_hidden()
            .cursor_text()
            .track_focus(&self.focus_handle)
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                window.focus(&focus_handle, cx);
            })
            .on_key_down(cx.listener(Self::on_key_down))
            .child(content)
    }
}
