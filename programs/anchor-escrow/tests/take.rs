use ::anchor_escrow::ESCROW_SEED;
use anchor_lang::system_program;
use anchor_litesvm::{AnchorLiteSVM, Signer, TestHelpers};
use anchor_spl::{
    associated_token::{get_associated_token_address, spl_associated_token_account},
    token::spl_token,
};
use solana_sdk::native_token::LAMPORTS_PER_SOL;

anchor_lang::declare_program!(anchor_escrow);

#[test]
fn test_take() {
    let mut ctx = AnchorLiteSVM::build_with_program(
        anchor_escrow::ID,
        include_bytes!("../../../target/deploy/anchor_escrow.so"),
    );

    let maker = ctx
        .svm
        .create_funded_account(10 * LAMPORTS_PER_SOL)
        .unwrap();

    let mint_a = ctx.svm.create_token_mint(&maker, 6).unwrap();
    let mint_b = ctx.svm.create_token_mint(&maker, 6).unwrap();
    let maker_ata_a = ctx
        .svm
        .create_associated_token_account(&mint_a.pubkey(), &maker)
        .unwrap();
    ctx.svm
        .mint_to(&mint_a.pubkey(), &maker_ata_a, &maker, 1000)
        .unwrap();

    let seed = 42u64;
    let escrow_pda = ctx.svm.get_pda(
        &[ESCROW_SEED, maker.pubkey().as_ref(), &seed.to_le_bytes()],
        &anchor_escrow::ID,
    );
    let vault = get_associated_token_address(&escrow_pda, &mint_a.pubkey());

    let make_ix = ctx
        .program()
        .accounts(anchor_escrow::client::accounts::Make {
            maker: maker.pubkey(),
            mint_a: mint_a.pubkey(),
            mint_b: mint_b.pubkey(),
            escrow: escrow_pda,
            maker_ata_a,
            vault,
            associated_token_program: spl_associated_token_account::ID,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        })
        .args(anchor_escrow::client::args::Make {
            seed,
            receive: 500,
            amount: 500,
        })
        .instruction()
        .unwrap();

    let result = ctx.execute_instruction(make_ix, &[&maker]).unwrap();
    result.assert_success();

    let taker = ctx
        .svm
        .create_funded_account(10 * LAMPORTS_PER_SOL)
        .unwrap();

    let taker_ata_a = ctx
        .svm
        .create_associated_token_account(&mint_a.pubkey(), &taker)
        .unwrap();
    let taker_ata_b = ctx
        .svm
        .create_associated_token_account(&mint_b.pubkey(), &taker)
        .unwrap();
    let maker_ata_b = ctx
        .svm
        .create_associated_token_account(&mint_b.pubkey(), &maker)
        .unwrap();
    ctx.svm
        .mint_to(&mint_b.pubkey(), &taker_ata_b, &maker, 1000)
        .unwrap();

    let take_ix = ctx
        .program()
        .accounts(anchor_escrow::client::accounts::Take {
            maker: maker.pubkey(),
            mint_a: mint_a.pubkey(),
            mint_b: mint_b.pubkey(),
            taker: taker.pubkey(),
            taker_ata_a,
            taker_ata_b,
            maker_ata_b,
            escrow: escrow_pda,
            vault,
            associated_token_program: spl_associated_token_account::ID,
            token_program: spl_token::ID,
            system_program: system_program::ID,
        })
        .args(anchor_escrow::client::args::Take {})
        .instruction()
        .unwrap();

    let result = ctx.execute_instruction(take_ix, &[&taker]).unwrap();
    result.assert_success();
}
