use {
    alloy::primitives::{Address, U256, utils::format_ether},
    std::{path::PathBuf, sync::Mutex},
    tokio::io::AsyncWriteExt,
};

pub(crate) enum Output {
    /// Output gets printend to stdout immediately when adding a row.
    Stdout,
    /// Output gets written to a CSV at the end of the program.
    Csv {
        file_path: PathBuf,
        data: Mutex<Vec<CsvRow>>,
        headers: Vec<String>,
    },
}

impl Output {
    pub fn new(path: Option<PathBuf>, vcow_claims: &[Address], cow_claims: &[Address]) -> Self {
        let headers: Vec<String> = ["date".to_string(), "price".to_string()]
            .into_iter()
            .chain(vcow_claims.iter().map(|addr| format!("vCoW ({addr})")))
            .chain(cow_claims.iter().map(|addr| format!("CoW ({addr})")))
            .collect();

        match path {
            None => {
                println!("{}", headers.join(", "));
                Self::Stdout
            }
            Some(path) => Self::Csv {
                file_path: path,
                data: Default::default(),
                headers,
            },
        }
    }

    pub fn add_row(&self, mut row: CsvRow) {
        row.vested_vcow.sort_by_key(|vesting| vesting.owner);
        row.vested_cow.sort_by_key(|vesting| vesting.owner);

        println!("{row}");
        match self {
            Self::Stdout => {}
            Self::Csv { data, .. } => {
                data.lock().unwrap().push(row);
            }
        }
    }

    pub async fn finish(self) {
        match self {
            Self::Stdout => {
                // do nothing since stdout prints results as we go
            }
            Self::Csv {
                file_path,
                data,
                headers,
            } => Self::write_csv(file_path, headers, data.into_inner().unwrap()).await,
        }
    }

    async fn write_csv(path: PathBuf, headers: Vec<String>, data: Vec<CsvRow>) {
        let mut file = tokio::fs::File::create(&path).await.unwrap();
        file.write_all(headers.join(",").as_bytes()).await.unwrap();
        for row in data {
            file.write_all(format!("\n{row}").as_bytes()).await.unwrap();
        }

        println!(
            "wrote results to {}",
            path.canonicalize().unwrap().to_str().unwrap()
        );
    }
}

pub struct CsvRow {
    pub date: chrono::NaiveDate,
    pub vested_vcow: Vec<VestedAmount>,
    pub vested_cow: Vec<VestedAmount>,
    pub price: f64,
}

impl std::fmt::Display for CsvRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "{}, {}, {}, {}",
            self.date,
            self.price,
            self.vested_vcow
                .iter()
                .map(|vesting| format_ether(vesting.amount))
                .collect::<Vec<_>>()
                .join(", "),
            self.vested_cow
                .iter()
                .map(|vesting| format_ether(vesting.amount))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

pub struct VestedAmount {
    pub owner: Address,
    pub amount: U256,
}

impl CsvRow {
    pub fn new(date: chrono::NaiveDate) -> Self {
        Self {
            date,
            vested_cow: Default::default(),
            vested_vcow: Default::default(),
            price: 0.,
        }
    }
}
