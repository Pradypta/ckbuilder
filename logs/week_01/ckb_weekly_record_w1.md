## Builder Track Weekly Report — Week 1

**Name:** Socha Pradypta  
**Week Ending:** 12-05-2026

### Courses Completed

- Read the **Nervos CKB whitepaper**: Motivation and Overview sections
- Studied **CKB Academy** theory:
  - Structure of a cell
  - Where the script code is located (code_hash, hash_type, cell deps)
  - Structure of a transaction
  - Difference between lock script and type script
- Completed **CKB Academy Lesson 2: CKB basic practical operation**:
  - Connected a wallet to CKB testnet and received 10 live cells of 100 CKB each
  - Built a transfer transaction by hand in JSON: cell deps, input (one of my live cells), output, outputs data
  - Generated the tx_hash and signing message, signed with my wallet, serialized the witness, and sent it to testnet: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x98881673a9378147815165f69b2e987ebf1ee141cf000d95d8cbccfef2c159fe)
- Read **[RFC 0022](https://github.com/nervosnetwork/rfcs/blob/master/rfcs/0022-transaction-structure/0022-transaction-structure.md)** (Transaction Structure)
- Analysed a real testnet transaction (sUDT code deployment): [View on Explorer](https://testnet.explorer.nervos.org/transaction/0xe12877ebd2c3c364dc46c5c992bcfaf4fee33fa13eebdf82c591fc9825aab769)

### Key Learnings

#### 1. State layer vs generation layer

CKB separates the **state layer** (Layer 1) from the **generation layer** (Layer 2).

- Layer 1 (CKB): stores and verifies state, secured by Proof-of-Work consensus
- Layer 2: does the computation and generates new state, then submits it to CKB

States can be generated in 4 ways:

1. **Local generator**: on the user's own device
2. **Web service**: a normal server (e.g. in-game items stored on CKB)
3. **State channel**: between users directly (e.g. Fiber Network)
4. **Generation chain**: another blockchain that submits results to CKB

#### 2. Cell model (UTXO-based)

A transaction consumes whole previous outputs and creates new ones.

- Spent cells = **dead cells**, unspent cells = **live cells**
- One transaction can have many inputs and outputs, as long as total outputs ≤ total inputs; the difference is the fee
- Inputs reference cells by **OutPoint** (tx_hash + index)

Since I've learned Cardano before, this feels familiar:

| Cardano (eUTXO)  | CKB (Cell)                |
| ---------------- | ------------------------- |
| UTXO             | Cell                      |
| Datum            | Cell data                 |
| Validator script | Lock script / Type script |
| Redeemer         | Witness                   |
| Min ADA          | Capacity (1 CKB = 1 byte) |

#### 3. How the cell works

- **1 CKB = 1 byte** of on-chain storage; 1 CKB = 10^8 shannon
- 4 fields: `capacity`, `lock`, `type`, `data`; total size must be ≤ capacity
- Minimum: plain cell **61 CKB**, token (xUDT) cell **~142 CKB**
- The CKB is a **deposit**, not a fee; only the transaction fee is spent

**Sending tokens (my own findings):**

- Like Ethereum, I need the native coin (CKB) for the fee
- Unlike Ethereum, the receiver's token needs its own cell, and the **sender provides the ~142 CKB** for it
- Sending **all** tokens → my cell's CKB moves to the receiver (only the fee is extra)
- Sending **part** → a new cell is needed → ~142 more CKB + fee
- The token amount doesn't matter; the **number of cells** does

#### 4. Scripts and code locating

- **Lock script** = who can spend the cell (runs on inputs only)
- **Type script** = rules for how the cell changes (runs on inputs **and** outputs)
- Scripts are **grouped**: the same script runs once for all matching cells
- The script's code lives in **another cell**, loaded via `cellDeps`

### Practical Progress

#### 1. Local devnet with OffCKB

Started a local CKB devnet with `offckb node`. The node RPC runs at `http://127.0.0.1:8114`, and OffCKB also starts an RPC proxy at `http://127.0.0.1:28114`.

<img src="./images/week_01_offckb_node.png" alt="offckb node running" width="600">

#### 2. First OffCKB project

Created my first project with `offckb create stussy-first-contract`:

- Template: CKB JavaScript VM project, **TypeScript**, npm
- Comes with a sample contract called `hello-world`
- OffCKB also installed **ckb-debugger v1.1.2** for running and debugging scripts locally

<img src="./images/week_01_offckb_create.png" alt="offckb create project" width="600">

#### 3. Building the sample contract

Ran `npm run build`. It bundles `contracts/hello-world/src/index.ts` with esbuild and compiles it to bytecode:

- `dist/hello-world.js`: bundled JavaScript
- `dist/hello-world.bc`: bytecode that gets deployed on-chain

<img src="./images/week_01_build_contract.png" alt="npm run build" width="600">

#### 4. Deploying to devnet

Ran `npm run deploy`, which calls `offckb deploy --network devnet --target dist --output deployment`:

- Deployed `hello-world.bc` with OffCKB's default devnet private key
- Tx hash: `0x717f98ebdc961a4a5daa2cdbff938c38a5e39f2260c73ba36f738c56916ae974`, committed on-chain

<img src="./images/week_01_deploy_contract.png" alt="npm run deploy" width="600">

#### 5. Transfer CKB

Followed the [Transfer CKB guide](https://docs.nervos.org/docs/dapp/transfer-ckb) (`examples/dApp/simple-transfer`) and sent CKB on both networks:

- **Devnet:** ran it against my local `offckb node`, using the pre-funded accounts from `offckb accounts`
- **Testnet:** ran it with `npm run start:testnet` and my own testnet account, sending 120 CKB: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x56e75b521498143286f2a7e8c75289bce977b15ae7c922219f2331606b28abc9)

<img src="./images/week_01_transfer_testnet.png" alt="Transfer CKB on testnet" width="600">

#### 6. Store Data on Cell

Followed the [Store Data on Cell guide](https://docs.nervos.org/docs/dapp/store-data-on-cell) and wrote a message into a cell on testnet, then read it back: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x49f488dc09faf3e92644b8a9ae490bb66feeeb291cd6b29627062d6fcf2bd969)

- Message: "Hi Stussy here, storing data on cell now!" (41 bytes)
- It's stored in `outputs_data` as **hex**, not a hash, so anyone can decode it back to the text

<img src="./images/week_01_store_data_testnet.png" alt="Store Data on Cell on testnet" width="600">

#### 7. xUDT

Followed the [Create Fungible Token guide](https://docs.nervos.org/docs/dapp/create-token) (`examples/dApp/xudt`) on testnet with my own testnet account:

- **Issue:** minted my own xUDT token 4 times (50 + 50 + 10 + 10 = 120). Last issue tx: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x3fb554625b08d1a4cfb1805e07db5ab51f2f0c3acc4a290256dded2b3c7b5885)
- **View:** queried my token by its xUDT args and saw all 4 token cells
- **Transfer:** sent 115 tokens to another address, keeping 5 as change. Receiver: [View on Explorer](https://testnet.explorer.nervos.org/address/ckt1qpuljza4azfdsrwjzdpea6442yfqadqhv7yzfu5zknlmtusm45hpuqgpqpyznc3awehpzam08hzlqa9yflwtxal0qqvjgsjh)

<img src="./images/week_01_xudt_issue.png" alt="xUDT issue token" width="600">

<img src="./images/week_01_xudt_view_transfer.png" alt="xUDT view and transfer token" width="600">

#### 8. Create DOB

Followed the [Create DOB guide](https://docs.nervos.org/docs/dapp/create-dob) (`examples/dApp/create-dob`) and created a Spore DOB on testnet with my own account: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x22272f8576b0b0a8467384a415e7537d970e6b7bf0f823584f5c864bde6c7c04)

- Uploaded a 27,516-byte JPEG; the whole image is stored on-chain in the Spore cell's data
- The Spore cell holds 27,677 CKB, because capacity covers every byte stored
- Read it back with "Check Spore Content" (contentType `image/jpeg`)

<img src="./images/week_01_create_dob_testnet.png" alt="Create DOB on testnet" width="600">

#### 9. Simple Lock

Followed the [Simple Lock guide](https://docs.nervos.org/docs/dapp/simple-lock) (`examples/dApp/simple-lock`): deployed a JavaScript hash-lock contract to testnet, locked CKB with a secret, then spent it by revealing the secret: [View on Explorer](https://testnet.explorer.nervos.org/transaction/0x3bda87483deefd7d09a671f0e0979de6dfaba526e5149f1d27aa9e635580a224)

- **Build the lock:** preimage "Hello Stussy" → blake2b hash `0xe3850de0…0d6d`, which goes into the lock args
- **Deposit:** funded the hash-lock address with 10,000 CKB
- **Wrong preimage:** revealing "Hello" failed with **error 11**, and the cells stayed untouched
- **Right preimage:** revealing "Hello Stussy" sent 99 CKB to the receiver. The preimage is now public in the witness (`0x…48656c6c6f20537475737379`)

<img src="./images/week_01_simple_lock_deploy_deposit.png" alt="Simple Lock deploy and deposit" width="600">

<img src="./images/week_01_simple_lock_wrong_preimage.png" alt="Simple Lock wrong preimage error 11" width="600">

<img src="./images/week_01_simple_lock_transfer.png" alt="Simple Lock transfer committed" width="600">

### Challenges

- I struggled to read the explorer at first: matching each part of the raw transaction (cell deps, inputs, outputs, witnesses) to what the explorer showed, and understanding why some outputs had a type script and others didn't.
- I finally understood that the **type script defines what a cell is and the rules it must follow**. Output #0 had a TYPE_ID type because it holds the sUDT contract code and needs a unique, permanent ID. Output #1 had no type because it's just plain CKB change, with no rules beyond ownership (the lock).
- In Lesson 2, my first send was **rejected because the fee was 0**. I had copied my live cell's capacity (`0x2540be400` = 100 CKB) straight into the output, so inputs − outputs = 0. The node needed at least 374 shannons.
  - Fix: lowered the output to 99.99999 CKB (`0x2540be018`), which left 1,000 shannons as the fee.
  - Then I had to **re-sign**. Changing any field changes the tx_hash, and the signature is made over the tx_hash, so the old signature was no longer valid.

### Next Week

- Learn building on CKB (JavaScript, TypeScript) using CCC (Common Chain Connector)
