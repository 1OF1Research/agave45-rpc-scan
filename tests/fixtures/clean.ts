// Planted fixture: no deprecated use, plus identifier-boundary traps.
// The test suite expects zero findings in this file.
export async function readState(conn: any, pubkey: any) {
  const info = await conn.getAccountInfo(pubkey);
  const many = await conn.getMultipleAccounts([pubkey]);
  const ok = await conn.isBlockhashValid("someblockhash");
  return { info, many, ok };
}

// Traps: these names merely contain a deprecated name as a substring
// of a longer identifier and must never be flagged.
export function getSupplyChainReport() { return "local helper, not an RPC"; }
export function mygetProgramAccountsCache() { return []; }
export const getTokenAccountsByOwnerName = "a label, not a call";
