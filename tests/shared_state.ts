/**
 * Shared mutable test state passed between suite modules.
 *
 * Early tests (resource manager, magic token, item NFT) write PDAs, mint
 * keypairs, and the player keypair here; later tests (search, marketplace,
 * crafting, full loop) read the same object. This avoids re-deriving seeds or
 * re-creating funded accounts across phases in a single `anchor test` / mocha run.
 *
 * All fields are optional except `resourceMints`, which is initialized as an empty
 * array and populated as resource mints are created.
 */
import { Keypair, PublicKey } from "@solana/web3.js";

/**
 * On devnet re-runs, mint accounts already exist on-chain. We only need the
 * public key to reference them — the private key is only required during first
 * creation.  This type allows storing either a full Keypair or just a PublicKey
 * wrapper read back from an on-chain PDA.
 */
export type MintRef = { publicKey: PublicKey };

export const state: {
  /** PDA for the resource manager authority account, set after initialize. */
  resourceAuthorityPda?: PublicKey;
  /** Public keys (or keypairs on first run) for each resource SPL mint. */
  resourceMints: MintRef[];
  /** PDA for the magic token program authority. */
  magicAuthorityPda?: PublicKey;
  /** Mint ref for the magic SPL token. */
  magicTokenMint?: MintRef;
  /** PDA for the item NFT program authority. */
  itemAuthorityPda?: PublicKey;
  /** Player account PDA used across game / marketplace flows. */
  playerPda?: PublicKey;
  /** Game config PDA when the program uses a global config account. */
  gameConfigPda?: PublicKey;
  /** Signing keypair for the player (may match `PLAYER_KEYPAIR` on disk). */
  player?: Keypair;
} = {
  resourceMints: [],
};
