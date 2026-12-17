use crate::command::argument_builder::{ArgumentBuilder, command};
use crate::command::context::command_context::CommandContext;
use crate::command::node::dispatcher::CommandDispatcher;
use crate::command::node::{CommandExecutor, CommandExecutorResult};
use pumpkin_util::permission::{Permission, PermissionDefault, PermissionRegistry};
use pumpkin_util::text::TextComponent;

const DESCRIPTION: &str = "Show local S31 performance counters.";
const PERMISSION: &str = "pumpkin:command.s31stats";

struct Stats;

impl CommandExecutor for Stats {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        if !context.source.output.is_console() {
            return Ok(0);
        }
        let server = context.source.server();
        context
            .source
            .send_message(TextComponent::text(server.s31.report(server, true)));
        Ok(1)
    }
}

pub fn register(dispatcher: &mut CommandDispatcher, registry: &PermissionRegistry) {
    registry.register_permission_or_panic(Permission::new(
        PERMISSION,
        DESCRIPTION,
        PermissionDefault::Deny,
    ));
    dispatcher.register(
        command("s31stats", DESCRIPTION)
            .requires(PERMISSION)
            .executes(Stats),
    );
}
