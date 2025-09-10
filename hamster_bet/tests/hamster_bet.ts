import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { HamsterBet } from "../target/types/hamster_bet";
import { Connection, Keypair, PublicKey, sendAndConfirmTransaction, SystemProgram, Transaction } from "@solana/web3.js";
import { createMint, getOrCreateAssociatedTokenAccount, mintTo, getAssociatedTokenAddress, TOKEN_PROGRAM_ID } from "@solana/spl-token"

import { BN } from "bn.js";

const connection = new Connection("http://localhost:8899");

describe("hamster_bet", () => {
  const provider = anchor.AnchorProvider.local();
  // Configure the client to use the local cluster.
  anchor.setProvider(provider);

  const creator = Keypair.fromSecretKey(new Uint8Array([
    117,  35, 204, 125, 239,  62, 238,  50, 245, 254,  74, 250,  29, 164, 241, 143,  35,  50, 160, 204, 124, 242, 108,  68, 208, 233,  23, 224, 233,  18, 128, 241, 173, 183,  37, 119, 223, 123, 218,  73,  82, 244, 108, 214, 158, 165, 236,  35, 185, 118,   3,   8,  61,  42, 103, 17,  24, 238,  97, 169, 253, 169,   5,   7
  ]));

  const program = anchor.workspace.hamsterBet as Program<HamsterBet>;

  it("Airdrop to Creator wallet", async () => {
    console.log(`Requesting airdrop to Creator for 1SOL : ${creator.publicKey.toBase58()}`)

    // 1 - Request Airdrop
    const signature = await connection.requestAirdrop(
      creator.publicKey,
      10 ** 9
    );
    // 2 - Fetch the latest blockhash
    const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash();
    // 3 - Confirm transaction success
    await connection.confirmTransaction({
      blockhash,
      lastValidBlockHeight,
      signature
    }, 'finalized');
    console.log("Creator wallet balance : ", (await connection.getBalance(creator.publicKey)) / 10 ** 9, "SOL")
  })

  let mint: PublicKey;
  let userTokenAccount: PublicKey;

  it("Create mint", async () => {
    mint = await createMint(connection, creator, creator.publicKey, creator.publicKey, 9)
    console.log('mint address: ', mint.toBase58());

    userTokenAccount = (await getOrCreateAssociatedTokenAccount(connection, creator, mint, creator.publicKey)).address
    await mintTo(connection, creator, mint, userTokenAccount, creator.publicKey, 1000000000)
    const tokenBalance = await connection.getTokenAccountBalance(userTokenAccount)
    console.log("token Balance in user:", tokenBalance.value.uiAmount)
    console.log('token successfully minted');
  })

  it("Is initialized!", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId)

    const currentTime = Math.floor(Date.now() / 1000);
    const bettingEndTime = currentTime + 3600;

    const createBetTx = await program.methods
      .initializeBet(new BN(bettingEndTime))
      .accounts({
        user: creator.publicKey,
        betAccount,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([creator])
      .transaction();

    createBetTx.feePayer = creator.publicKey
    createBetTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    const sig = await sendAndConfirmTransaction(connection, createBetTx, [creator]);

    console.log(await getBetState(betAccount));

  });
  
  it("Place bet", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId)
    const [vaultAccount] = PublicKey.findProgramAddressSync([Buffer.from("vault")], program.programId)

    const vaultTokenAccount = PublicKey.findProgramAddressSync([Buffer.from("vault"), mint.toBuffer()], program.programId)[0]
    
    const transaction = new Transaction();
    const transferIx = SystemProgram.transfer({
      fromPubkey: creator.publicKey,
      toPubkey: vaultAccount,
      lamports: 890_880,
    });

    transaction.add(transferIx);

    const placeBetTx = await program.methods
      .placeBet(new BN(2), new BN(1000000000))
      .accounts({
        user: creator.publicKey,
        betAccount,
        vault: vaultAccount,
        userTokenAccount,
        vaultTokenAccount,
        mint,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([creator])
      .transaction();

    placeBetTx.feePayer = creator.publicKey
    placeBetTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    transaction.add(placeBetTx);

    const sig = await sendAndConfirmTransaction(connection, placeBetTx, [creator]);

    console.log(await getBetState(betAccount));
  });

  it("Set winner", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId);

    const setWinnerTx = await program.methods
      .setWinner(new BN(3))
      .accounts({
        user: creator.publicKey,
        betAccount,
      })
      .signers([creator])
      .transaction();

    setWinnerTx.feePayer = creator.publicKey
    setWinnerTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    const sig = await sendAndConfirmTransaction(connection, setWinnerTx, [creator]);

    console.log(await getBetState(betAccount));
  })

  it("Settle bet", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId);

    const [vaultAccount] = PublicKey.findProgramAddressSync([Buffer.from("vault")], program.programId);
    const [vaultTokenAccount] = PublicKey.findProgramAddressSync([Buffer.from("vault"), mint.toBuffer()], program.programId);

    const settleBetTx = await program.methods
      .settleBet()
      .accounts({
        user: creator.publicKey,
        bettor: creator.publicKey,
        betAccount,
        vault: vaultAccount,
        userTokenAccount,
        vaultTokenAccount,
        mint,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([creator])
      .transaction();

    settleBetTx.feePayer = creator.publicKey
    settleBetTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    const sig = await sendAndConfirmTransaction(connection, settleBetTx, [creator]);

    console.log(await getBetState(betAccount));
  })

  
  it("Is initialized!", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId)

    const currentTime = Math.floor(Date.now() / 1000);
    const bettingEndTime = currentTime + 3600;

    const createBetTx = await program.methods
      .initializeBet(new BN(bettingEndTime))
      .accounts({
        user: creator.publicKey,
        betAccount,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([creator])
      .transaction();

    createBetTx.feePayer = creator.publicKey
    createBetTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    const sig = await sendAndConfirmTransaction(connection, createBetTx, [creator]);

    console.log(await getBetState(betAccount));

  });

  async function getBetState(betAccount: PublicKey) {
    const betState = await program.account.betState.fetch(betAccount);
    return {
      bettors: betState.bettors.map(pubkey => pubkey.toBase58()),
      bets: betState.bets.map(bet => bet.toNumber()),
      betNumbers: betState.betNumbers.map(number => number),
      positionBets: betState.positionBets.map(bet => bet.toNumber()),
      bettorCount: betState.bettorCount.toNumber(),
      totalPot: betState.totalPot.toNumber(),
      bettingEndTime: betState.bettingEndTime.toNumber(),
      winnerNumber: betState.winnerNumber,
    };
  }

  async function getWinnerBettors() {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId);
    const betState = await getBetState(betAccount);
    const winnerBettors = betState.bettors.filter((bettor, index) => betState.betNumbers[index] === betState.winnerNumber);
    return winnerBettors;
  }
  
});
