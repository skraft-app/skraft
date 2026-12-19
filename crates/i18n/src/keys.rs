//! The keys a text names, by every name a reader may give them: its stored and macOS names,
//! its symbol, the catalog's (`key.*`). What a search reads a key by: the command palette's
//! shortcut (`shortcut_query`), the user guide's site (docs/guide.md#search).

/// A key named in texts and searched by its names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// ⌘ on macOS, Ctrl elsewhere: one modifier, as the shortcuts store it.
    Command,
    Shift,
    /// ⌥ on macOS, Alt elsewhere.
    Alt,
    Space,
    Delete,
    Escape,
    Enter,
    Tab,
}

impl Key {
    pub const ALL: [Key; 8] = [Key::Command, Key::Shift, Key::Alt, Key::Space, Key::Delete, Key::Escape, Key::Enter, Key::Tab];

    /// Its names, lowercase: the fixed ones and the current locale's.
    pub fn names(self) -> Vec<String> {
        let (fixed, shown): (&[&str], Vec<String>) = match self {
            Key::Command => (&["cmd", "command", "ctrl", "control", "⌘"], vec![t!("key.ctrl"), t!("key.command")]),
            Key::Shift => (&["shift", "⇧"], vec![t!("key.shift")]),
            Key::Alt => (&["alt", "option", "⌥"], vec![t!("key.alt"), t!("key.option")]),
            Key::Space => (&["space", "␣"], vec![t!("key.space")]),
            Key::Delete => (&["delete", "del", "backspace", "⌫", "⌦"], vec![t!("key.delete")]),
            Key::Escape => (&["esc", "escape", "⎋"], vec![t!("key.escape")]),
            Key::Enter => (&["enter", "return", "↩", "⏎"], vec![t!("key.enter")]),
            Key::Tab => (&["tab", "⇥"], vec![t!("key.tab")]),
        };
        let mut names: Vec<String> = fixed.iter().map(|n| n.to_string()).chain(shown.iter().map(|n| n.to_lowercase())).collect();
        names.sort();
        names.dedup();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn a_key_has_its_names_in_the_locale() {
        crate::set_locale("fr");
        assert!(Key::Shift.names().contains(&"maj".to_string()));
        assert!(Key::Escape.names().contains(&"échap".to_string()));
        assert!(Key::Command.names().contains(&"⌘".to_string()));
    }
}
