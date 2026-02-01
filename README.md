# vCoW / CoW Token Vesting Analyse

Dieses Programm analysisert die Vestingplaene von vCoW und CoW token Allokationen.
vCoW vesting wird auf dem vCoW contract selbst ([0xD057B63f5E69CF1B929b356b579Cba08D7688048](https://etherscan.io/address/0xD057B63f5E69CF1B929b356b579Cba08D7688048)) mit der Funktion `cumulativeVestedBalance(address)` ueberprueft.
Der Fortschritt von CoW vesting Plaenen wird mittels des allocation modules ([0x582A254713b65c140840ade25A692fBe2610682d](https://etherscan.io/address/0x582A254713b65c140840ade25A692fBe2610682d)) und den Funktionen `claimableCow(address)` and `allocation(address)` nachverfolgt. Die Menge an gevesteten tokens ist die Summe der claimable tokens und der der claimed tokens (zurueckgegeben von der `allocation()` Funktion).
Fuer jeden Tag im eingestellten Zeitraum wird der erste Block des Tages gefunden und die Werte fuer den Tag ermittelt und festgehalten. Fuer historische Analysen wird ein ethereum archive node benoetigt.
Zusaetzlich ermittlet das Program auch den [Preis](https://www.coingecko.com/en/coins/cow-protocol) des CoW tokens an dem Tag mit der Coingecko API ermittelt (<https://docs.coingecko.com/reference/coins-id-ohlc-range>). Dafuer wird ein coingecko pro API key benoetigt.

### Benutzung

1. Rust installieren: <https://rust-lang.org/learn/get-started/>
2. Repository auschecken
3. Programm ausfuehren: `cargo run -- <Argumente>`

```
cargo run -- --help
Usage: token_tracking [OPTIONS] --rpc-url <RPC_URL> --coingecko-api-key <COINGECKO_API_KEY>

Options:
  -r, --rpc-url <RPC_URL>
          RPC used to query the blockchain. Needs to be an archive node when analysing old historic data. (ethereum mainnet) [env: RPC_URL=]
  -s, --start-date <START_DATE>
          When to start the analysis [env: START_DATE=] [default: today]
  -e, --end-date <END_DATE>
          When to end the analysis [env: END_DATE=] [default: today]
  -o, --output-file <OUTPUT_FILE>
          Where to write the output CSV file. If this is not set results will be written to stdout [env: OUTPUT_FILE=]
  -v, --vcow-vesting-claims <VCOW_VESTING_CLAIMS>
          Addresses with cCoW token vesting claim you want to analyse (airdrop, or team allocation) [env: VCOW_VESTING_CLAIMS=]
  -c, --cow-vesting-claims <COW_VESTING_CLAIMS>
          Addresses with CoW token vesting claims you want to analyse [env: COW_VESTING_CLAIMS=]
      --coingecko-api-key <COINGECKO_API_KEY>
          Coingecko pro API key used to fetch historic prices [env: COINGECKO_API_KEY=]
  -h, --help
          Print help
```

Falls mit `-o` ein Pfad fuer die Reportdatei angegeben wurde, wird eine CSV Datei mit folgendem Format erstellt:
```
date,price (EUR),vCoW (<VCOW Addresse 1>),CoW (<COW Addresse 1>),
2022-04-08, 0.49871, 67423.112250071686356535, 67423.112250071686356535
...
```
Entsprechend der konfiguerierten vCoW und CoW Allokationsaddressen werden mehr oder weniger Spalten hinzugefuegt.
