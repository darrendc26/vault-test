use anchor_lang::prelude::{msg, program_pack::Pack};
use anchor_spl::{
    associated_token::{self, spl_associated_token_account},
    token::spl_token,
};
use solana_sdk::instruction::AccountMeta;
use std::{result, vec};
use test_vault::{
    state::{user, vault},
    ID,
};
use {
    anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas},
    litesvm::LiteSVM,
    litesvm_token::{
        spl_token::ID as TOKEN_PROGRAM_ID, CreateAssociatedTokenAccount, CreateMint, MintTo,
    },
    solana_account::Account,
    solana_address::Address,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_message::Message,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_pubkey::Pubkey,
    solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::path::PathBuf,
};

static PROGRAM_ID: Address =
    Address::from_str_const("2DueGUQWCTjFWidjKvRFG8j4UpzT5Rsu8ujpddxfx3vb");

fn setup() -> (LiteSVM, Keypair) {
    let mut program = LiteSVM::new();
    let payer = Keypair::new();

    program
        .airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    let so_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy/test_vault.so");

    let program_data = std::fs::read(so_path).unwrap();
    program.add_program(PROGRAM_ID, &program_data);

    (program, payer)
}

#[test]
fn litesvm_tests() {
    let (mut program, payer) = setup();

    let maker = payer.pubkey();

    // Initialize vault
    let (vault, _bump) = Pubkey::find_program_address(&[b"vault"], &PROGRAM_ID);
    msg!("vault: {}", vault);

    let asset_mint = CreateMint::new(&mut program, &payer)
        .decimals(6)
        .authority(&maker)
        .send()
        .unwrap();
    msg!("asset_mint: {}", asset_mint);

    let collateral_mint = CreateMint::new(&mut program, &payer)
        .decimals(6)
        .authority(&maker)
        .send()
        .unwrap();
    msg!("collateral_mint: {}", collateral_mint);
    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(vault, false),
            AccountMeta::new(maker, false),
            AccountMeta::new(asset_mint, false),
            AccountMeta::new(collateral_mint, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::Initialize {}.data(),
    };

    let message = Message::new(&[ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();

    let tx = Transaction::new(&[&payer], message, recent_blockhash);
    let result = program.send_transaction(tx).unwrap();

    println!("✅ InitializeVault succeeded");
    println!("CU used: {}", result.compute_units_consumed);
    println!("Signature: {}", result.signature);

    // Initialize user
    let user = Keypair::new();
    program
        .airdrop(&user.pubkey(), 10 * LAMPORTS_PER_SOL)
        .unwrap();

    let (user_account, _) =
        Pubkey::find_program_address(&[b"user", user.pubkey().as_ref()], &PROGRAM_ID);

    msg!("user_account: {}", user_account);

    let init_user_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(user_account, false),
            AccountMeta::new(user.pubkey(), false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::InitializeUser {}.data(),
    };

    let message_init_user = Message::new(&[init_user_ix], Some(&user.pubkey()));
    let tx = Transaction::new(&[&user], message_init_user, recent_blockhash);
    let result = program.send_transaction(tx).unwrap();
    println!("✅ InitializeUser succeeded");
    println!("CU used: {}", result.compute_units_consumed);
    println!("Signature: {}", result.signature);

    // Create vault and user asset ATA
    let user_wsol_ata = CreateAssociatedTokenAccount::new(&mut program, &payer, &asset_mint)
        .owner(&user.pubkey())
        .send()
        .unwrap();
    msg!("User wsol ATA : {}", user_wsol_ata);
    let vault_pubkey = Pubkey::new_from_array(vault.to_bytes());
    let asset_mint_pubkey = Pubkey::new_from_array(asset_mint.to_bytes());

    let vault_wsol_ata = CreateAssociatedTokenAccount::new(&mut program, &payer, &asset_mint)
        .owner(&vault)
        .send()
        .unwrap();

    msg!("Vault wsol ATA : {}", vault_wsol_ata);

    // Deposit wsol (ASSET)
    MintTo::new(
        &mut program,
        &payer,
        &asset_mint,
        &user_wsol_ata,
        10_000_000,
    )
    .send()
    .unwrap();

    msg!("Minted to user");

    let deposit_wsol_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(user.pubkey(), false),
            AccountMeta::new(user_account, false),
            AccountMeta::new(vault, false),
            AccountMeta::new(user_wsol_ata, false),
            AccountMeta::new(vault_wsol_ata, false),
            AccountMeta::new(asset_mint, false),
            AccountMeta::new(collateral_mint, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::DepositWsol { amount: 10_000 }.data(),
    };
    let message_deposit_wsol = Message::new(&[deposit_wsol_ix], Some(&user.pubkey()));
    let deposit_wsol_tx = Transaction::new(&[&user], message_deposit_wsol, recent_blockhash);
    let result = program.send_transaction(deposit_wsol_tx).unwrap();
    let vault_account = program.get_account(&vault).unwrap();
    let vault_data =
        test_vault::state::Vault::try_deserialize(&mut vault_account.data.as_ref()).unwrap();

    let user_acc_data = program.get_account(&user_account).unwrap();
    let user_data =
        test_vault::state::User::try_deserialize(&mut user_acc_data.data.as_ref()).unwrap();

    assert_eq!(vault_data.total_wsol_deposits, 10_000);
    assert_eq!(user_data.total_wsol_deposits, 10_000);
    println!("✅ DepositWsol succeeded");
    println!("CU used: {}", result.compute_units_consumed);
    println!("Signature: {}", result.signature);

    // Withdraw wsol (ASSET)
    let withdraw_wsol_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(user.pubkey(), false),
            AccountMeta::new(user_account, false),
            AccountMeta::new(vault, false),
            AccountMeta::new(vault_wsol_ata, false),
            AccountMeta::new(user_wsol_ata, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::WithdrawWsol { amount: 10_000 }.data(),
    };
    let message_withdraw_wsol = Message::new(&[withdraw_wsol_ix], Some(&user.pubkey()));
    let withdraw_wsol_tx = Transaction::new(&[&user], message_withdraw_wsol, recent_blockhash);
    let result = program.send_transaction(withdraw_wsol_tx).unwrap();
    let vault_account = program.get_account(&vault).unwrap();
    let vault_data =
        test_vault::state::Vault::try_deserialize(&mut vault_account.data.as_ref()).unwrap();

    let user_acc_data = program.get_account(&user_account).unwrap();
    let user_data =
        test_vault::state::User::try_deserialize(&mut user_acc_data.data.as_ref()).unwrap();
    assert_eq!(vault_data.total_wsol_deposits, 0);
    assert_eq!(user_data.total_wsol_deposits, 0);
    println!("✅ WithdrawWsol succeeded");
    println!("CU used: {}", result.compute_units_consumed);

    // Create vault and user asset ATA
    let user_usdc_ata = CreateAssociatedTokenAccount::new(&mut program, &payer, &collateral_mint)
        .owner(&user.pubkey())
        .send()
        .unwrap();
    msg!("User usdc ATA : {}", user_usdc_ata);

    let vault_usdc_ata = CreateAssociatedTokenAccount::new(&mut program, &payer, &collateral_mint)
        .owner(&vault)
        .send()
        .unwrap();

    msg!("Vault usdc ATA : {}", vault_usdc_ata);

    // Deposit USDC (Collateral)
    MintTo::new(
        &mut program,
        &payer,
        &collateral_mint,
        &user_usdc_ata,
        10_000_000,
    )
    .send()
    .unwrap();

    msg!("Minted to user");

    let deposit_usdc_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(user.pubkey(), false),
            AccountMeta::new(user_account, false),
            AccountMeta::new(vault, false),
            AccountMeta::new(user_usdc_ata, false),
            AccountMeta::new(vault_usdc_ata, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::DepositUsdc { amount: 10_000 }.data(),
    };
    let message_deposit_usdc = Message::new(&[deposit_usdc_ix], Some(&user.pubkey()));
    let deposit_usdc_tx = Transaction::new(&[&user], message_deposit_usdc, recent_blockhash);
    let result = program.send_transaction(deposit_usdc_tx).unwrap();

    println!("✅ DepositUsdc succeeded");
    println!("CU used: {}", result.compute_units_consumed);
    println!("Signature: {}", result.signature);

    let vault_account = program.get_account(&vault).unwrap();
    let vault_data =
        test_vault::state::Vault::try_deserialize(&mut vault_account.data.as_ref()).unwrap();

    let user_acc_data = program.get_account(&user_account).unwrap();
    let user_data =
        test_vault::state::User::try_deserialize(&mut user_acc_data.data.as_ref()).unwrap();

    assert_eq!(vault_data.total_usdc_deposits, 10_000);
    assert_eq!(user_data.total_usdc_deposits, 10_000);

    // Withdraw usdc (Collateral)
    let withdraw_usdc_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(user.pubkey(), false),
            AccountMeta::new(user_account, false),
            AccountMeta::new(vault, false),
            AccountMeta::new(vault_usdc_ata, false),
            AccountMeta::new(user_usdc_ata, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: test_vault::instruction::WithdrawUsdc { amount: 10_000 }.data(),
    };
    let message_withdraw_usdc = Message::new(&[withdraw_usdc_ix], Some(&user.pubkey()));
    let withdraw_usdc_tx = Transaction::new(&[&user], message_withdraw_usdc, recent_blockhash);
    let result = program.send_transaction(withdraw_usdc_tx).unwrap();
    let vault_account = program.get_account(&vault).unwrap();
    let vault_data =
        test_vault::state::Vault::try_deserialize(&mut vault_account.data.as_ref()).unwrap();

    let user_acc_data = program.get_account(&user_account).unwrap();
    let user_data =
        test_vault::state::User::try_deserialize(&mut user_acc_data.data.as_ref()).unwrap();
    assert_eq!(vault_data.total_usdc_deposits, 0);
    assert_eq!(user_data.total_usdc_deposits, 0);
    println!("✅ WithdrawUsdc succeeded");
    println!("CU used: {}", result.compute_units_consumed);
}
