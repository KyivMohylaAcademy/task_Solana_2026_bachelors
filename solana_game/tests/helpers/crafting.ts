import * as splToken from "@solana/spl-token";
import { Keypair, PublicKey } from "@solana/web3.js";

import { findItemMintAuthority, findItemMetadata, findNftMetadata, findMasterEdition } from "./pdas";
import { ctx } from "./ctx";

export const RECIPES: [number, number][][] = [
  [[1, 3], [0, 1], [3, 1]],
  [[0, 2], [2, 1], [5, 1]],
  [[3, 4], [1, 2], [2, 1]],
  [[1, 4], [2, 2], [5, 2]],
];

export function buildCraftRemAccounts(
  nftMintKp: Keypair,
  itemType: number,
  crafter: Keypair = ctx.player,
  crafterResourceAtas: PublicKey[] = ctx.playerResourceAtas,
): {
  remainingAccounts: { pubkey: PublicKey; isSigner: boolean; isWritable: boolean }[];
  crafterNftAta: PublicKey;
  itemMetaPda: PublicKey;
} {
  const [itemMintAuth] = findItemMintAuthority();
  const [itemMetaPda]  = findItemMetadata(nftMintKp.publicKey);
  const [nftMetaPda]   = findNftMetadata(nftMintKp.publicKey);
  const [masterEdPda]  = findMasterEdition(nftMintKp.publicKey);
  const crafterNftAta  = splToken.getAssociatedTokenAddressSync(
    nftMintKp.publicKey, crafter.publicKey, false, splToken.TOKEN_PROGRAM_ID
  );

  const remainingAccounts = [
    ...RECIPES[itemType].flatMap(([rt]) => [
      { pubkey: ctx.resourceMints[rt],       isSigner: false, isWritable: true  },
      { pubkey: crafterResourceAtas[rt],     isSigner: false, isWritable: true  },
    ]),
    { pubkey: itemMintAuth,                  isSigner: false, isWritable: false },
    { pubkey: nftMintKp.publicKey,           isSigner: true,  isWritable: true  },
    { pubkey: crafterNftAta,                 isSigner: false, isWritable: true  },
    { pubkey: itemMetaPda,                   isSigner: false, isWritable: true  },
    { pubkey: nftMetaPda,                    isSigner: false, isWritable: true  },
    { pubkey: masterEdPda,                   isSigner: false, isWritable: true  },
  ];

  return { remainingAccounts, crafterNftAta, itemMetaPda };
}
