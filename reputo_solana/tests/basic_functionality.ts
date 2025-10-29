import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Keypair } from "@solana/web3.js";
import { Reputo } from "../target/types/reputo";
import { expect } from "chai";

describe("Basic Reputo Functionality", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.reputo_solana as Program<Reputo>;
  const provider = anchor.getProvider();

  let user: Keypair;
  let userAccountPDA: PublicKey;
  let configPDA: PublicKey;

  before(async () => {
    user = Keypair.generate();
    
    // Airdrop SOL to user for testing
    const signature = await provider.connection.requestAirdrop(
      user.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(signature);

    // Derive PDAs
    [userAccountPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("user"), user.publicKey.toBuffer()],
      program.programId
    );

    [configPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("config")],
      program.programId
    );
  });

  it("Can register a user", async () => {
    await program.methods
      .registerUser()
      .accounts({
        userAccount: userAccountPDA,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    const userAccount = await program.account.userAccount.fetch(userAccountPDA);
    expect(userAccount.owner.toString()).to.equal(user.publicKey.toString());
    expect(userAccount.isVerified).to.be.false;
    expect(userAccount.creditScore).to.equal(0);
    expect(userAccount.loanCount).to.equal(0);
  });

  it("Can mark user as verified", async () => {
    await program.methods
      .markVerified()
      .accounts({
        userAccount: userAccountPDA,
        user: user.publicKey,
      })
      .signers([user])
      .rpc();

    const userAccount = await program.account.userAccount.fetch(userAccountPDA);
    expect(userAccount.isVerified).to.be.true;
  });

  it("Can compute credit score (with dummy value)", async () => {
    await program.methods
      .computeScore()
      .accounts({
        userAccount: userAccountPDA,
        user: user.publicKey,
      })
      .signers([user])
      .rpc();

    const userAccount = await program.account.userAccount.fetch(userAccountPDA);
    expect(userAccount.creditScore).to.equal(75); // Placeholder value
  });

  it("Can request a loan", async () => {
    const principal = new anchor.BN(1000);
    const interestBps = 500; // 5%
    const collateral = new anchor.BN(1200);

    const [loanAccountPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("loan"), user.publicKey.toBuffer(), Buffer.from([0])],
      program.programId
    );

    await program.methods
      .requestLoan(principal, interestBps, collateral)
      .accounts({
        userAccount: userAccountPDA,
        loanAccount: loanAccountPDA,
        user: user.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    const loanAccount = await program.account.loanAccount.fetch(loanAccountPDA);
    expect(loanAccount.borrower.toString()).to.equal(user.publicKey.toString());
    expect(loanAccount.principal.toString()).to.equal(principal.toString());
    expect(loanAccount.interestBps).to.equal(interestBps);
    expect(loanAccount.outstanding.toString()).to.equal(principal.toString());
    expect(loanAccount.collateral.toString()).to.equal(collateral.toString());
    expect(loanAccount.autoRepayEnabled).to.be.false;
    expect(loanAccount.repayAccumulator.toString()).to.equal("0");

    // Check user loan count increased
    const userAccount = await program.account.userAccount.fetch(userAccountPDA);
    expect(userAccount.loanCount).to.equal(1);
  });

  it("Can repay loan", async () => {
    const repayAmount = new anchor.BN(300);
    
    const [loanAccountPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("loan"), user.publicKey.toBuffer(), Buffer.from([0])],
      program.programId
    );

    await program.methods
      .repayLoan(repayAmount)
      .accounts({
        loanAccount: loanAccountPDA,
        user: user.publicKey,
      })
      .signers([user])
      .rpc();

    const loanAccount = await program.account.loanAccount.fetch(loanAccountPDA);
    expect(loanAccount.outstanding.toString()).to.equal("700"); // 1000 - 300
    expect(loanAccount.repayAccumulator.toString()).to.equal("300");
  });

  it("Prevents unverified users from requesting loans", async () => {
    const unverifiedUser = Keypair.generate();
    
    // Airdrop SOL
    const signature = await provider.connection.requestAirdrop(
      unverifiedUser.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(signature);

    const [unverifiedUserPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("user"), unverifiedUser.publicKey.toBuffer()],
      program.programId
    );

    // Register unverified user
    await program.methods
      .registerUser()
      .accounts({
        userAccount: unverifiedUserPDA,
        user: unverifiedUser.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([unverifiedUser])
      .rpc();

    const [loanAccountPDA] = PublicKey.findProgramAddressSync(
      [Buffer.from("loan"), unverifiedUser.publicKey.toBuffer(), Buffer.from([0])],
      program.programId
    );

    // Try to request loan - should fail
    try {
      await program.methods
        .requestLoan(new anchor.BN(1000), 500, new anchor.BN(1200))
        .accounts({
          userAccount: unverifiedUserPDA,
          loanAccount: loanAccountPDA,
          user: unverifiedUser.publicKey,
          systemProgram: anchor.web3.SystemProgram.programId,
        })
        .signers([unverifiedUser])
        .rpc();
      
      expect.fail("Should have thrown an error");
    } catch (error) {
      expect(error.error.errorMessage).to.include("User is not verified");
    }
  });
});