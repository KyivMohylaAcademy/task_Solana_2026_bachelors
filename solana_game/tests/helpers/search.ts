import * as anchor from "@coral-xyz/anchor";
import * as splToken from "@solana/spl-token";
import { keccak_256 } from "@noble/hashes/sha3";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";

import { findResourceMintAuth, SYSVAR_CLOCK } from "./pdas";
import { airdrop } from "./utils";

export function predictResources(
  slot: bigint,
  timestamp: bigint,
  playerKey: PublicKey
): number[] {
  const buf = Buffer.alloc(48);
  buf.writeBigUInt64LE(slot, 0);
  buf.writeBigInt64LE(timestamp, 8);
  playerKey.toBuffer().copy(buf, 16);
  const hash = keccak_256(buf);
  return [hash[0] % 6, hash[7] % 6, hash[14] % 6];
}

export function buildSearchRemAccounts(
  resources: number[],
  resourceMints: PublicKey[],
  recipientAtas: PublicKey[]
): { pubkey: PublicKey; isSigner: boolean; isWritable: boolean }[] {
  return resources.flatMap((rt) => [
    { pubkey: findResourceMintAuth(rt)[0], isSigner: false, isWritable: false },
    { pubkey: resourceMints[rt],           isSigner: false, isWritable: true  },
    { pubkey: recipientAtas[rt],           isSigner: false, isWritable: true  },
  ]);
}

export async function readClock(
  connection: Connection
): Promise<{ slot: bigint; timestamp: bigint }> {
  const info = await connection.getAccountInfo(SYSVAR_CLOCK, "confirmed");
  const data = Buffer.from(info!.data);
  return {
    slot:      data.readBigUInt64LE(0),
    timestamp: data.readBigInt64LE(32),
  };
}

export async function searchWithRetry(
  srProgram: any,
  owner: Keypair,
  resourceMints: PublicKey[],
  ownerAtas: PublicKey[],
  connection: Connection
): Promise<number[]> {
  const { slot, timestamp } = await readClock(connection);

  for (let sOff = 0; sOff <= 5; sOff++) {
    for (let tOff = 0; tOff <= 3; tOff++) {
      const resources = predictResources(
        slot + BigInt(sOff),
        timestamp + BigInt(tOff),
        owner.publicKey
      );
      try {
        await srProgram.methods
          .searchResources()
          .accounts({ owner: owner.publicKey })
          .remainingAccounts(buildSearchRemAccounts(resources, resourceMints, ownerAtas))
          .signers([owner])
          .rpc({ commitment: "confirmed" });
        return resources;
      } catch {

      }
    }
  }
  throw new Error("searchWithRetry: all 24 offset combinations failed");
}

export async function gatherResources(
  connection: Connection,
  srProgram: any,
  resourceMints: PublicKey[],
  playerAtas: PublicKey[],
  payer: Keypair,
  needed: number[]
): Promise<void> {
  const current = new Array(6).fill(0);

  for (let i = 0; i < 6; i++) {
    try {
      const acc = await splToken.getAccount(
        connection, playerAtas[i], "confirmed", splToken.TOKEN_2022_PROGRAM_ID
      );
      current[i] = Number(acc.amount);
    } catch {
      current[i] = 0;
    }
  }

  let attempts = 0;
  while (!needed.every((n, i) => current[i] >= n) && attempts < 60) {
    attempts++;
    const helper = Keypair.generate();
    await airdrop(connection, helper.publicKey, 3e9);

    const helperAtas = resourceMints.map((m) =>
      splToken.getAssociatedTokenAddressSync(
        m, helper.publicKey, false, splToken.TOKEN_2022_PROGRAM_ID
      )
    );
    const batchTx = new anchor.web3.Transaction();
    for (let i = 0; i < 6; i++) {
      batchTx.add(
        splToken.createAssociatedTokenAccountInstruction(
          payer.publicKey, helperAtas[i], helper.publicKey, resourceMints[i],
          splToken.TOKEN_2022_PROGRAM_ID
        )
      );
    }
    await anchor.web3.sendAndConfirmTransaction(
      connection, batchTx, [payer], { commitment: "confirmed" }
    );

    await srProgram.methods
      .initializePlayer()
      .accounts({ owner: helper.publicKey })
      .signers([helper])
      .rpc();

    const gotResources = await searchWithRetry(
      srProgram, helper, resourceMints, helperAtas, connection
    ).catch(() => null);
    if (!gotResources) continue;

    for (const rt of gotResources) {
      if (current[rt] >= needed[rt]) continue;
      const bal = Number(
        (await splToken.getAccount(
          connection, helperAtas[rt], "confirmed", splToken.TOKEN_2022_PROGRAM_ID
        )).amount
      );
      if (bal <= 0) continue;
      const toMove = Math.min(bal, needed[rt] - current[rt]);
      await splToken.transferChecked(
        connection, helper, helperAtas[rt], resourceMints[rt],
        playerAtas[rt], helper, BigInt(toMove), 0, [],
        { commitment: "confirmed" }, splToken.TOKEN_2022_PROGRAM_ID
      );
      current[rt] += toMove;
    }
  }
}
