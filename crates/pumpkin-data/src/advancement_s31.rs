//! Keep the protocol and selector types without linking the vanilla advancement tree.
use crate::advancement_data::*;
use pumpkin_util::identifier::Identifier;
use pumpkin_util::text::TextComponent;
use pumpkin_util::text::{color::Color, hover::HoverEvent, style::Style};
use std::fmt::Display;
use std::hash::{Hash, Hasher};
use std::sync::LazyLock;
pub struct Advancement {
    pub id: Identifier,
    pub parent: Option<Identifier>,
    pub send_telemetry: bool,
    pub display: Option<&'static AdvancementDisplay>,
    pub reward: &'static AdvancementReward,
    pub requirements: &'static [&'static [&'static str]],
    pub criteria: &'static [&'static str],
    pub criteria_definitions: &'static [AdvancementCriterion],
}
impl Display for Advancement {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.id)
    }
}
impl Hash for Advancement {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
impl PartialEq<Self> for Advancement {
    fn eq(&self, other: &Self) -> bool {
        other.id == self.id
    }
}
impl Eq for Advancement {}
impl Advancement {
    pub fn option_name(&self) -> Option<TextComponent> {
        match self.display {
            Some(display) => {
                let mut over = display.get_title();
                let color = Color::Named(display.frame_type.get_color());
                *over.0.style = Style::default().color(color);
                over = over.add_text("\n").add_child(display.get_description());
                let mut text = display.get_title();
                text.0.style.hover_event = Some(HoverEvent::show_text(over));
                Some(text.wrap_in_square_brackets().color(color))
            }
            None => None,
        }
    }
    pub fn name(&self) -> TextComponent {
        self.option_name()
            .unwrap_or(TextComponent::text(self.id.to_string()))
    }

    pub fn from_name(_: &str) -> Option<&'static Self> {
        None
    }
    pub fn from_minecraft_name(_: &str) -> Option<&'static Self> {
        None
    }
    pub fn get_advancements_list() -> [&'static Advancement; 0] {
        []
    }
    pub const fn get_identifier_list() -> [Identifier; 0] {
        []
    }
    pub const fn is_root(&self) -> bool {
        self.parent.is_none()
    }
    pub fn get_criterion(&self, name: &str) -> Option<&'static AdvancementCriterion> {
        self.criteria_definitions.iter().find(|c| c.name == name)
    }
}

pub static ADVANCEMENT_TREE: LazyLock<AdvancementTree> = LazyLock::new(AdvancementTree::default);
