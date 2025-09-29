import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

// SDK imports (client-side) for reading Core assets
import { fetchAssetV1, MPL_CORE_PROGRAM_ID } from "@metaplex-foundation/mpl-core";
import { createUmi } from "@metaplex-foundation/umi-bundle-defaults";
import { createSignerFromKeypair } from "@metaplex-foundation/umi";
import { fromWeb3JsKeypair, fromWeb3JsPublicKey } from "@metaplex-foundation/umi-web3js-adapters";

describe("core_demo", () => {
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);
  const wallet = provider.wallet as anchor.Wallet;

  const program = anchor.workspace.CoreDemo as Program<any>; // typed via IDL when generated

  it("mints a Core asset and updates URI", async () => {
    // Derive our project authority PDA to match program logic
    const [projectAuthority] = PublicKey.findProgramAddressSync(
      [Buffer.from("authority")],
      program.programId
    );

    // Asset PDA: let the client choose a stable seed, e.g., random key's pubkey
    const asset = Keypair.generate(); // created by core program CPI
    // 1) Mint
    await (program.methods as any)
      .mintCoreAsset(wallet.publicKey, "Demo Asset", "https://example.com/1.json")
      .accounts({
        payer: wallet.publicKey,
        owner: wallet.publicKey,
        asset: asset.publicKey,
        projectAuthority,
        mplCoreProgram: MPL_CORE_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([]) // no extra signers; CPI does creation
      .rpc();

    // Create a Umi context for mpl-core fetch
    const umi = createUmi(provider.connection)
      .use({
        install(umiInstance) {
          umiInstance.identity = createSignerFromKeypair(
            umiInstance,
            fromWeb3JsKeypair(wallet.payer)
          );
        }
      });

    // 2) Update URI
    await (program.methods as any)
      .updateAssetUri(asset.publicKey, "https://example.com/updated.json")
      .accounts({
        payer: wallet.publicKey,
        asset: asset.publicKey,
        projectAuthority,
        mplCoreProgram: MPL_CORE_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const updated = await fetchAssetV1(umi, fromWeb3JsPublicKey(asset.publicKey));
    assert.equal(updated.uri, "https://example.com/updated.json");
  });
});
