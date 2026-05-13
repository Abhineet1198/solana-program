import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calci } from "../target/types/calci";
import { assert } from "chai";

describe("calci", () => {

  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Calci as Program<Calci>;

  // Derive PDA
  const [caliAcc] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("calculator"),
      provider.wallet.publicKey.toBuffer(),
    ],
    program.programId
  );

  it("Initialize Calculator Account", async () => {

    const tx = await program.methods
      .initialize()
      .accounts({
        payer: provider.wallet.publicKey,
        caliAcc: caliAcc,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("Transaction Signature:", tx);

    // Fetch account
    const account = await program.account.calculator.fetch(caliAcc);

    // Check result initialized to 0
    assert.equal(account.calResult, 0);

    // Check payer
    assert.equal(
      account.payer.toBase58(),
      provider.wallet.publicKey.toBase58()
    );
  });

  it("Addition", async () => {

    await program.methods
      .add(5, 10)
      .accounts({
        caliAcc: caliAcc,
      })
      .rpc();

    const account = await program.account.calculator.fetch(caliAcc);

    assert.equal(account.calResult, 15);
  });

  it("Subtraction", async () => {

    await program.methods
      .sub(20, 5)
      .accounts({
        caliAcc: caliAcc,
      })
      .rpc();

    const account = await program.account.calculator.fetch(caliAcc);

    assert.equal(account.calResult, 15);
  });

  it("Multiplication", async () => {

    await program.methods
      .mult(5, 5)
      .accounts({
        caliAcc: caliAcc,
      })
      .rpc();

    const account = await program.account.calculator.fetch(caliAcc);

    assert.equal(account.calResult, 25);
  });

  it("Division", async () => {

    await program.methods
      .div(20, 5)
      .accounts({
        caliAcc: caliAcc,
      })
      .rpc();

    const account = await program.account.calculator.fetch(caliAcc);

    assert.equal(account.calResult, 4);
  });

});