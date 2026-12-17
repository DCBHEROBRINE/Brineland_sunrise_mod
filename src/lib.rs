use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(brineland_welcome(event.name)));
        }
    }
}

fn brineland_welcome(player: &str) -> String {
    format!("§0[§5§lBRINELAND§0] §8» §7Welcome back, §d{player}§7! §8(§5Lunar §8| §5Feather §8| §5Essential Mode§8)")
}

#[cfg(test)]
mod tests {
    #[test]
    fn formats_brineland_banner() {
        let msg = super::brineland_welcome("Alex");
        assert!(msg.contains("BRINELAND"));
        assert!(msg.contains("Alex"));
    }
}
