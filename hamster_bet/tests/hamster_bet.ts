import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { HamsterBet } from "../target/types/hamster_bet";
import { Connection, Keypair, PublicKey, sendAndConfirmTransaction } from "@solana/web3.js";

const connection = new Connection("http://localhost:8899");

describe("hamster_bet", () => {
  const provider = anchor.AnchorProvider.local();
  // Configure the client to use the local cluster.
  anchor.setProvider(provider);

  const creator = Keypair.generate();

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

  it("Is initialized!", async () => {
    const [betAccount] = PublicKey.findProgramAddressSync([Buffer.from("bet")], program.programId)
    // Add your test here.
    const createBetTx = await program.methods
      .createBet()
      .accounts({
        user: creator.publicKey,
        betAccount,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([creator])
      .transaction();

    createBetTx.feePayer = creator.publicKey
    createBetTx.recentBlockhash = (await connection.getLatestBlockhash()).blockhash

    console.log(await connection.simulateTransaction(createBetTx));

    const sig = await sendAndConfirmTransaction(connection, createBetTx, [creator]);
    console.log(sig);

    const betState = await program.account.betState.fetch(betAccount);
    console.log(betState);

  });
  
});
