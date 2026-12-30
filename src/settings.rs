//! Settings for ChannelListCollapse.
//!
//! The first three keys (`showButton`, `collapseTarget`, `shortcut`) are the
//! original ChannelListCollapse settings and keep their labels and values.
//! The other settings belong to the panels that work with the 0.3.16 API.

use phencord_sdk::Settings;

#[derive(Clone, Debug, PartialEq, Eq, Settings)]
pub struct ChannelListCollapseSettings {
   #[setting(
      key = "showButton",
      label = "Toggle Button",
      description = "Show a button in the channel header that collapses and opens the channel list",
      default = true
   )]
   pub show_button:            bool,
   #[setting(
      key = "collapseTarget",
      label = "What to Collapse",
      description = "The whole channel list column, including the user panel, or the channel list itself",
      default = "sidebar",
      options = [
            ("Whole channel list column", "sidebar"),
            ("Channel list only", "channels"),
        ]
   )]
   pub collapse_target:        String,
   #[setting(
      key = "shortcut",
      label = "Toggle Shortcut",
      description = "Key combination that collapses and opens the channel list in the current server",
      default = "ctrl-shift-backspace",
      options = [
            ("Ctrl+Shift+Backspace", "ctrl-shift-backspace"),
            ("Ctrl+Alt+Backspace", "ctrl-alt-backspace"),
            ("F8", "f8"),
            ("Off", "off"),
        ]
   )]
   pub shortcut:               String,
   #[setting(
      key = "showMessageInputButton",
      label = "Message Input Button",
      description = "Show a button in the channel header that collapses and opens the message input",
      default = true
   )]
   pub show_message_input:     bool,
   #[setting(
      key = "shortcutMessageInput",
      label = "Message Input Shortcut",
      description = "Key combination that collapses and opens the message input",
      default = "off",
      options = [
            ("Off", "off"),
            ("F9", "f9"),
            ("F10", "f10"),
            ("F11", "f11"),
            ("F12", "f12"),
        ]
   )]
   pub shortcut_message_input: String,
   #[setting(
      key = "showProfileButton",
      label = "User Profile Button",
      description = "Show a button in the channel header that hides and shows user profile popouts",
      default = true
   )]
   pub show_profile:           bool,
   #[setting(
      key = "shortcutProfile",
      label = "User Profile Shortcut",
      description = "Key combination that hides and shows user profile popouts",
      default = "off",
      options = [
            ("Off", "off"),
            ("F8", "f8"),
            ("F9", "f9"),
            ("F10", "f10"),
            ("F11", "f11"),
            ("F12", "f12"),
        ]
   )]
   pub shortcut_profile:       String,
}

impl ChannelListCollapseSettings {
   /// Whether the header button of a global panel is shown.
   pub fn show_button_for(&self, panel_id: &str) -> bool {
      match panel_id {
         "message-input" => self.show_message_input,
         "profile" => self.show_profile,
         _ => false,
      }
   }

   /// The shortcut setting value of a global panel, `None` when it has none.
   pub fn panel_shortcut(&self, panel_id: &str) -> Option<&str> {
      match panel_id {
         "message-input" => Some(self.shortcut_message_input.as_str()),
         "profile" => Some(self.shortcut_profile.as_str()),
         _ => None,
      }
   }
}
