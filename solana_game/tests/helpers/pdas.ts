import { PublicKey } from "@solana/web3.js";

export const RESOURCE_MANAGER_ID = new PublicKey(
  "4rU7Ychxm4LUmzGBG7TExYu39ze2AGnTzrLksjoPvfPh"
);
export const MAGIC_TOKEN_ID = new PublicKey(
  "7MqZonwzBaRYd3tChwm4tojvUn4QsPLxCP2G6uWfnjaX"
);
export const SEARCH_ID = new PublicKey(
  "DNxm661rhQsmdZZjchAd1bikVgdoTgDg2FGWk34VhZju"
);
export const ITEM_NFT_ID = new PublicKey(
  "AHBFf8YRHEYrpdj4NJiWWFWGrFX8Nia47yA6RgGreB8k"
);
export const CRAFTING_ID = new PublicKey(
  "CBLFi67Mbe1RfTrzWbzoipEKjvcDJZxKRgm71kTgMc9a"
);
export const MARKETPLACE_ID = new PublicKey(
  "Gxm5RpJtsZ9jVuALLgGLi3nRTwcTxKoT48Dy9iyX8qWG"
);
export const MPL_METADATA_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);
export const SYSVAR_CLOCK = new PublicKey(
  "SysvarC1ock11111111111111111111111111111111"
);

export const GAME_CONFIG_SEED        = Buffer.from("game_config");
export const RESOURCE_MINT_AUTH_SEED = Buffer.from("resource_mint_authority");
export const MAGIC_MINT_AUTH_SEED    = Buffer.from("magic_mint_authority");
export const PLAYER_SEED             = Buffer.from("player");
export const ITEM_METADATA_SEED      = Buffer.from("item_metadata");
export const ITEM_MINT_AUTH_SEED     = Buffer.from("item_mint_authority");
Buffer.from("cpi_authority");
export const LISTING_SEED            = Buffer.from("listing");

export function findGameConfig(): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([GAME_CONFIG_SEED], RESOURCE_MANAGER_ID);
}

export function findResourceMintAuth(type: number): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [RESOURCE_MINT_AUTH_SEED, Buffer.from([type])],
    RESOURCE_MANAGER_ID
  );
}

export function findMagicMintAuth(): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([MAGIC_MINT_AUTH_SEED], MAGIC_TOKEN_ID);
}

export function findPlayerPda(ownerKey: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [PLAYER_SEED, ownerKey.toBuffer()],
    SEARCH_ID
  );
}

export function findItemMintAuthority(): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([ITEM_MINT_AUTH_SEED], ITEM_NFT_ID);
}

export function findItemMetadata(mintKey: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [ITEM_METADATA_SEED, mintKey.toBuffer()],
    ITEM_NFT_ID
  );
}

export function findNftMetadata(mintKey: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      MPL_METADATA_ID.toBuffer(),
      mintKey.toBuffer(),
    ],
    MPL_METADATA_ID
  );
}

export function findMasterEdition(mintKey: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      Buffer.from("metadata"),
      MPL_METADATA_ID.toBuffer(),
      mintKey.toBuffer(),
      Buffer.from("edition"),
    ],
    MPL_METADATA_ID
  );
}

export function findListing(mintKey: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [LISTING_SEED, mintKey.toBuffer()],
    MARKETPLACE_ID
  );
}
