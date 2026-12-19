// Planted fixture: known Agave 4.5 deprecated use. Do not "fix" —
// the test suite expects exactly these findings.
const { Connection } = require("@solana/web3.js");
const conn = new Connection("https://api.mainnet-beta.solana.com");

async function scanWallet(owner) {
  const accounts = await conn.getProgramAccounts(programId);
  const owned = await conn.getTokenAccountsByOwner(owner, { programId });
  const supply = await fetch("https://api.mainnet-beta.solana.com/v0/circulating-supply");
  return { accounts, owned, supply };
}

async function feeOrNull(message) {
  const fee = await conn.getFeeForMessage(message);
  if (fee === null) {
    throw new Error("blockhash expired"); // relied on the pre-4.5 null
  }
  return fee;
}
