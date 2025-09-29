use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke_signed;
use mpl_core::{
    instructions::{CreateV1CpiBuilder, CreateV1Args, UpdateV1CpiBuilder, UpdateArgs},
    types::{PluginAuthority},
    ID as MPL_CORE_ID,
};

declare_id!("HpqpwQfNFKAAWZYw7qe3zzhq462Q8A2WfDogGsvZy3J9");

#[program]
pub mod core_demo {
    use super::*;

    /// Initialize a project authority PDA that will be used to sign CPIs into mpl-core.
    pub fn init_authority(_ctx: Context<InitAuthority>) -> Result<()> {
        Ok(())
    }

    /// Mint a Core asset (NFT-like) owned by `owner`.
    pub fn mint_core_asset(ctx: Context<MintCoreAsset>, name: String, uri: String) -> Result<()> {
        // Derive PDA signer seeds
        let bump = ctx.bumps.project_authority;
        let seeds: &[&[u8]] = &[b"authority".as_ref(), &[bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        let args = UpdateArgs {
        authority: Some(PluginAuthority::Owner),
        fields: vec![
            UpdateField::Name(new_name),
            UpdateField::Uri(new_uri),
        ],
    };
        // CreateV1 CPI
         CreateV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .payer(&ctx.accounts.payer.to_account_info())
        .authority(Some(&ctx.accounts.project_authority.to_account_info()))
        .owner(Some(&ctx.accounts.owner.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        .args(CreateV1Args {
            name,
            uri,
            authority: Some(PluginAuthority::Owner),
        })
        .invoke_signed(signer)?;

        UpdateV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
            .asset(&ctx.accounts.asset.to_account_info())
            .payer(&ctx.accounts.payer.to_account_info())
            .authority(Some(&ctx.accounts.project_authority.to_account_info()))
            .update_args(args)
            .invoke_signed(signer)?;

        Ok(())
    }

    /// Update only the URI of an existing asset.
    pub fn update_asset_uri(ctx: Context<UpdateAssetUri>, new_uri: String) -> Result<()> {
        let bump = ctx.bumps.project_authority;
        let seeds: &[&[u8]] = &[b"authority".as_ref(), &[bump]];
        let signer: &[&[&[u8]]] = &[seeds];

        let args = UpdateArgs {
        authority: Some(PluginAuthority::Owner),
        fields: vec![
            UpdateField::Name(new_name),
            UpdateField::Uri(new_uri),
        ],
    };


        UpdateV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
            .asset(&ctx.accounts.asset.to_account_info())
            .payer(&ctx.accounts.payer.to_account_info())
            .authority(Some(&ctx.accounts.project_authority.to_account_info()))
            .update_args(args)
            .invoke_signed(signer)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitAuthority<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        seeds = [b"authority"],
        bump,
    )]
    /// CHECK: signer-only PDA
    pub project_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintCoreAsset<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: verified by mpl-core
    pub owner: UncheckedAccount<'info>,
    #[account(mut)]
    /// CHECK: created by mpl-core
    pub asset: UncheckedAccount<'info>,
    #[account(
        seeds = [b"authority"],
        bump,
    )]
    /// CHECK: signer PDA
    pub project_authority: UncheckedAccount<'info>,
    #[account(address = MPL_CORE_ID)]
    /// CHECK: external program
    pub mpl_core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateAssetUri<'info> {
    pub asset: AccountInfo<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    /// CHECK: checked by mpl-core
    pub asset: UncheckedAccount<'info>,
    #[account(
        seeds = [b"authority"],
        bump,
    )]
    /// CHECK: signer PDA
    pub project_authority: UncheckedAccount<'info>,
    #[account(address = MPL_CORE_ID)]
    /// CHECK: external program
    pub mpl_core_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}
