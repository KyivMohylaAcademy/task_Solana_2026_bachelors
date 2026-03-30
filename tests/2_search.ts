import { assert } from "chai";
import { TOKEN_2022_PROGRAM_ID } from "@solana/spl-token";

import {
  SEARCH_COOLDOWN_MS,
  adminKeypair,
  bn,
  ensureGameInitialized,
  ensurePlayerRegistered,
  ensureResourceAtas,
  expectError,
  getPrograms,
  getProvider,
  getResourceBalances,
  searchOnce,
  sleep,
} from "./helpers/utils";

describe("2. Search", () => {
  const provider = getProvider();
  const programs = getPrograms();
  const admin = adminKeypair(provider);

  it("rejects invalid remaining accounts layout", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const player = await ensurePlayerRegistered(provider, programs, admin);
    const resourceAtas = await ensureResourceAtas(provider, admin, addresses);

    const invalidRemainingAccounts = [
      ...addresses.resourceMints.map((mint) => ({
        pubkey: mint,
        isSigner: false,
        isWritable: true,
      })),
      ...resourceAtas.slice(0, resourceAtas.length - 1).map((ata) => ({
        pubkey: ata,
        isSigner: false,
        isWritable: true,
      })),
    ];

    await expectError(
      programs.search.methods
        .searchResources()
        .accounts({
          owner: admin.publicKey,
          player,
          gameConfig: addresses.gameConfig,
          mintAuthority: addresses.mintAuthority,
          searchAuthority: addresses.searchAuthority,
          resourceManagerProgram: programs.resourceManager.programId,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .remainingAccounts(invalidRemainingAccounts)
        .rpc(),
      "Invalid remaining accounts"
    );
  });

  it("rejects direct resource minting outside the search CPI path", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const resourceAtas = await ensureResourceAtas(provider, admin, addresses);

    await expectError(
      programs.resourceManager.methods
        .mintResource(0, bn(1))
        .accounts({
          owner: admin.publicKey,
          gameConfig: addresses.gameConfig,
          resourceMint: addresses.resourceMints[0],
          tokenAccount: resourceAtas[0],
          mintAuthority: addresses.mintAuthority,
          searchAuthority: addresses.searchAuthority,
          tokenProgram: TOKEN_2022_PROGRAM_ID,
        })
        .rpc(),
      ["Unauthorized caller", "Signature verification failed"]
    );
  });

  it("mints exactly 3 resources on a successful search", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const player = await ensurePlayerRegistered(provider, programs, admin);

    const balancesBefore = await getResourceBalances(provider, admin.publicKey, addresses);
    await searchOnce(provider, programs, admin, addresses, player);
    const balancesAfter = await getResourceBalances(provider, admin.publicKey, addresses);

    const gained = balancesAfter.reduce(
      (total, balance, index) => total + (balance - balancesBefore[index]),
      0
    );
    assert.equal(gained, 3);
  });

  it("enforces the search cooldown", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const player = await ensurePlayerRegistered(provider, programs, admin);

    await expectError(
      searchOnce(provider, programs, admin, addresses, player),
      "cooldown"
    );
  });

  it("allows searching again after cooldown expires", async () => {
    const addresses = await ensureGameInitialized(provider, programs);
    const player = await ensurePlayerRegistered(provider, programs, admin);
    await sleep(SEARCH_COOLDOWN_MS);

    const balancesBefore = await getResourceBalances(provider, admin.publicKey, addresses);
    await searchOnce(provider, programs, admin, addresses, player);
    const balancesAfter = await getResourceBalances(provider, admin.publicKey, addresses);

    const gained = balancesAfter.reduce(
      (total, balance, index) => total + (balance - balancesBefore[index]),
      0
    );
    assert.equal(gained, 3);
  });
});
