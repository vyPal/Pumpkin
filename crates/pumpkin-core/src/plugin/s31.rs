//! Shared gameplay data for the S31 build without a plugin host.
//!
//! Some paths use the event payload itself as their result. Pass it
//! straight through without a registry or lock.

use crate::server::Server;
use std::sync::Arc;

pub mod api {
    pub mod events;
    pub mod tab_list;
}
pub use api::events::*;

/// Zero-sized compatibility for shared event call sites and macros.
pub(crate) struct NoPlugins;

#[expect(
    clippy::unused_self,
    clippy::extra_unused_type_parameters,
    reason = "Shared gameplay macros and call sites require the typed event method signatures"
)]
impl NoPlugins {
    pub(crate) const fn has_handlers<E: Payload>(&self) -> bool {
        false
    }

    pub(crate) const fn fire_blocking<E: Payload>(&self, _: &Arc<Server>, event: E) -> E {
        event
    }

    pub(crate) fn fire<E: Payload>(&self, _: &Arc<Server>, event: E) -> std::future::Ready<E> {
        std::future::ready(event)
    }
}
