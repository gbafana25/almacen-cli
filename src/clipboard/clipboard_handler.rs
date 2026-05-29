use std::{io::Write, process::{Command, Stdio}};

use arboard::Clipboard;
pub enum SystemTypes {
    Linux, // use xclip command for linux
    Other, // use rust crate arboard for all other systems
}

pub struct ClipboardHandler {
    pub system_type: SystemTypes,
    pub clipboard_arboard: Clipboard,
    pub command: Vec<String>,
}

impl ClipboardHandler {
    pub fn new(sys_type: SystemTypes) -> anyhow::Result<Self> {
        Ok(Self { system_type: sys_type, clipboard_arboard: Clipboard::new().unwrap(), command: vec!["xclip".to_string(), "-selection".to_string(), "clipboard".to_string()] })
    }

    pub fn copy_to_clipboard(&mut self, content: &str) -> anyhow::Result<()> {
        match &self.system_type {
            SystemTypes::Linux => self.linux_copy_to_clipboard(content),
            SystemTypes::Other => self.arboard_copy_to_clipboard(content),
        }
    }

    fn linux_copy_to_clipboard(&self, content: &str) -> anyhow::Result<()> {
        match Command::new(&self.command[0])
        .args([&self.command[1], &self.command[2]])
        .stdin(Stdio::piped())
        .spawn() {
            Ok(mut child) => {
                match child
                    .stdin
                    .as_mut()
                    .unwrap()
                    .write_all(content.as_bytes()) {
                        Ok(_) => {
                            println!("Secret copied to clipboard");
                            Ok(())
                        },
                        Err(e) => Err(e.into()),
                    }
            },
            Err(e) => Err(e.into()),
        }
    
    }

    fn arboard_copy_to_clipboard(&mut self, content: &str) -> anyhow::Result<()> {
        match self.clipboard_arboard.set_text(content) {
            Ok(_) => {
                println!("Secret copied to clipboard");
                Ok(())
            },
            Err(e) => Err(e.into())
        }
    }

}