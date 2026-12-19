// Planted fixture: boundary placements of deprecated names.
// The test suite expects exactly two findings in this file: the
// supply method alone on its line, and the largest-accounts method
// after a dot. (The names are kept out of these comments on purpose:
// a text scanner flags comment mentions too, by design.)
getSupply
let largest = client.getLargestAccounts();
let program_accounts = client.get_program_accounts(); // snake_case: not an RPC name, no finding
