import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey } from "@solana/web3.js";
import { ResourceManager } from "../../target/types/resource_manager";
import { Search } from "../../target/types/search";
import { Crafting } from "../../target/types/crafting";
import { Marketplace } from "../../target/types/marketplace";

export interface GameCtx {
  rmProgram: Program<ResourceManager>;
  srProgram: Program<Search>;
  crProgram: Program<Crafting>;
  mpProgram: Program<Marketplace>;
  admin: Keypair;
  player: Keypair;
  buyer: Keypair;
  resourceMints: PublicKey[];
  magicTokenMint: PublicKey;
  playerResourceAtas: PublicKey[];
  playerMagicAta: PublicKey;
  nftMint: Keypair;
  nftMint2: Keypair;
  nftMintElderStaff: Keypair;
  nftMintArmor: Keypair;
  nftMintBracelet: Keypair;
  gameConfigPda: PublicKey;
}

export const ctx = {} as GameCtx;
