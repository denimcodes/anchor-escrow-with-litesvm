pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("5PouaFk3HezaQpwJV7abr6kvRHLHSgMyfmu8JXuCqdNC");

#[program]
pub mod anchor_escrow_with_litesvm {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }
}
