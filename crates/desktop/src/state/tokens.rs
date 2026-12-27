use comet_core::CometClient;
use gpui::Context;

use crate::components::ToastKind;
use crate::modals::ActiveModal;
use crate::runtime::spawn_tokio;

use super::CometApp;

impl CometApp {
    pub fn open_cli_tokens_modal(&mut self, cx: &mut Context<Self>) {
        self.newly_created_cli_token = None;
        self.cli_tokens_error = None;
        self.cli_token_name_input
            .update(cx, |input, cx| input.clear(cx));
        self.active_modal = Some(ActiveModal::CliTokens);
        self.modal_scroll.reset();
        self.cli_tokens_scroll.reset();
        self.load_cli_tokens(cx);
        cx.notify();
    }

    pub fn load_cli_tokens(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else {
            return;
        };
        self.cli_tokens_loading = true;
        self.cli_tokens_error = None;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client.list_cli_tokens().await.map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.cli_tokens_loading = false;
                match res {
                    Ok(tokens) => this.cli_tokens = tokens,
                    Err(err) => this.cli_tokens_error = Some(err),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn create_cli_token(&mut self, cx: &mut Context<Self>) {
        if self.creating_cli_token {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        let label = {
            let raw = self
                .cli_token_name_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            if raw.is_empty() {
                "Personal CLI".to_string()
            } else {
                raw
            }
        };
        self.creating_cli_token = true;
        self.cli_tokens_error = None;
        let api_url = self.api_url.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            let raw_token = client
                .create_cli_token(&label)
                .await
                .map_err(|e| e.to_string())?;
            let tokens = client.list_cli_tokens().await.ok();
            Ok::<_, String>((raw_token, tokens))
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.creating_cli_token = false;
                match res {
                    Ok((raw_token, tokens)) => {
                        this.newly_created_cli_token = Some(raw_token);
                        this.cli_token_name_input
                            .update(cx, |input, cx| input.clear(cx));
                        if let Some(list) = tokens {
                            this.cli_tokens = list;
                        }
                        this.notify_toast(ToastKind::Success, "CLI token generated", cx);
                    }
                    Err(err) => {
                        this.cli_tokens_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn revoke_cli_token(&mut self, token_id: String, cx: &mut Context<Self>) {
        if self.revoking_cli_token_id.is_some() {
            return;
        }
        let Some(token) = self.token.clone() else {
            return;
        };
        self.revoking_cli_token_id = Some(token_id.clone());
        self.cli_tokens_error = None;
        let api_url = self.api_url.clone();
        let id_for_req = token_id.clone();
        cx.notify();

        let rx = spawn_tokio(async move {
            let client = CometClient::new(&api_url, &token);
            client
                .revoke_cli_token(&id_for_req)
                .await
                .map_err(|e| e.to_string())
        });

        cx.spawn(async move |this, cx| {
            let Ok(res) = rx.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.revoking_cli_token_id = None;
                match res {
                    Ok(()) => {
                        this.cli_tokens.retain(|t| t.id != token_id);
                        this.notify_toast(ToastKind::Info, "CLI token revoked", cx);
                    }
                    Err(err) => {
                        this.cli_tokens_error = Some(err);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
