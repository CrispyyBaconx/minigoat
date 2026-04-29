#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupCredentials {
    pub server_url: String,
    pub client_token: String,
}

impl SetupCredentials {
    pub fn new(server_url: impl AsRef<str>, client_token: impl AsRef<str>) -> Self {
        Self {
            server_url: server_url.as_ref().trim().to_string(),
            client_token: client_token.as_ref().trim().to_string(),
        }
    }

    pub fn is_complete(&self) -> bool {
        !self.server_url.is_empty() && !self.client_token.is_empty()
    }
}

#[cfg(windows)]
mod platform {
    use super::SetupCredentials;
    use native_windows_gui::{self as nwg, NativeUi};
    use std::cell::RefCell;
    use std::rc::Rc;
    use tokio::sync::oneshot;

    #[derive(Default)]
    pub struct SetupDialog {
        window: nwg::Window,
        layout: nwg::GridLayout,
        server_label: nwg::Label,
        server_input: nwg::TextInput,
        token_label: nwg::Label,
        token_input: nwg::TextInput,
        save_button: nwg::Button,
        cancel_button: nwg::Button,
        result_sender: RefCell<Option<oneshot::Sender<Option<SetupCredentials>>>>,
    }

    pub struct SetupDialogUi {
        inner: Rc<SetupDialog>,
        default_handler: RefCell<Option<nwg::EventHandler>>,
    }

    impl SetupDialog {
        fn submit(&self) {
            let credentials =
                SetupCredentials::new(self.server_input.text(), self.token_input.text());
            let result = credentials.is_complete().then_some(credentials);

            if let Some(sender) = self.result_sender.borrow_mut().take() {
                let _ = sender.send(result);
            }

            self.window.close();
        }

        fn cancel(&self) {
            if let Some(sender) = self.result_sender.borrow_mut().take() {
                let _ = sender.send(None);
            }

            self.window.close();
        }

        pub fn set_result_sender(&self, sender: oneshot::Sender<Option<SetupCredentials>>) {
            *self.result_sender.borrow_mut() = Some(sender);
        }
    }

    impl nwg::NativeUi<SetupDialogUi> for SetupDialog {
        fn build_ui(mut data: SetupDialog) -> Result<SetupDialogUi, nwg::NwgError> {
            nwg::Window::builder()
                .flags(nwg::WindowFlags::WINDOW | nwg::WindowFlags::VISIBLE)
                .size((430, 160))
                .position((300, 300))
                .title("Minigoat - Setup")
                .build(&mut data.window)?;

            nwg::Label::builder()
                .text("Server URL:")
                .parent(&data.window)
                .build(&mut data.server_label)?;

            nwg::TextInput::builder()
                .parent(&data.window)
                .build(&mut data.server_input)?;

            nwg::Label::builder()
                .text("Client token:")
                .parent(&data.window)
                .build(&mut data.token_label)?;

            nwg::TextInput::builder()
                .parent(&data.window)
                .password(Some('*'))
                .build(&mut data.token_input)?;

            nwg::Button::builder()
                .text("Save")
                .parent(&data.window)
                .build(&mut data.save_button)?;

            nwg::Button::builder()
                .text("Cancel")
                .parent(&data.window)
                .build(&mut data.cancel_button)?;

            nwg::GridLayout::builder()
                .parent(&data.window)
                .spacing(4)
                .child(0, 0, &data.server_label)
                .child(1, 0, &data.server_input)
                .child(0, 1, &data.token_label)
                .child(1, 1, &data.token_input)
                .child(0, 2, &data.save_button)
                .child(1, 2, &data.cancel_button)
                .build(&data.layout)?;

            let ui = SetupDialogUi {
                inner: Rc::new(data),
                default_handler: Default::default(),
            };

            let event_ui = Rc::downgrade(&ui.inner);
            let handle_events = move |evt, _evt_data, handle| {
                if let Some(ui) = event_ui.upgrade() {
                    match evt {
                        nwg::Event::OnWindowClose => ui.cancel(),
                        nwg::Event::OnButtonClick => {
                            if &handle == &ui.save_button {
                                ui.submit();
                            } else if &handle == &ui.cancel_button {
                                ui.cancel();
                            }
                        }
                        _ => {}
                    }
                }
            };

            *ui.default_handler.borrow_mut() = Some(nwg::full_bind_event_handler(
                &ui.inner.window.handle,
                handle_events,
            ));

            Ok(ui)
        }
    }

    impl Drop for SetupDialogUi {
        fn drop(&mut self) {
            let handler = self.default_handler.borrow();
            if let Some(handler) = handler.as_ref() {
                nwg::unbind_event_handler(handler);
            }
        }
    }

    pub async fn get_setup_credentials() -> Option<SetupCredentials> {
        let (tx, rx) = oneshot::channel();

        std::thread::spawn(move || {
            nwg::init().expect("Failed to initialize Native Windows GUI");

            let app = SetupDialog::default();
            app.set_result_sender(tx);

            let _ui = SetupDialog::build_ui(app).expect("Failed to build setup UI");
            nwg::dispatch_thread_events();
        });

        rx.await.unwrap_or(None)
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::SetupCredentials;
    use std::io::{self, IsTerminal, Write};

    pub async fn get_setup_credentials() -> Option<SetupCredentials> {
        if !io::stdin().is_terminal() {
            eprintln!(
                "No terminal is available. Run minigoat in a terminal once to configure Gotify credentials."
            );
            return None;
        }

        println!("\n=== Minigoat Setup ===");
        println!("Enter your Gotify server URL and an existing Gotify client token.");
        println!("Create a token in the Gotify WebUI under Clients.\n");

        print!("Server URL: ");
        io::stdout().flush().ok()?;
        let mut server_url = String::new();
        io::stdin().read_line(&mut server_url).ok()?;

        print!("Client token: ");
        io::stdout().flush().ok()?;
        let client_token = rpassword::read_password().ok()?;

        let credentials = SetupCredentials::new(server_url, client_token);
        credentials.is_complete().then_some(credentials)
    }
}

pub use platform::get_setup_credentials;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_credentials_trim_input() {
        let credentials = SetupCredentials::new(" https://push.example.com/ ", " CTOKEN ");

        assert_eq!(credentials.server_url, "https://push.example.com/");
        assert_eq!(credentials.client_token, "CTOKEN");
    }
}
