use alloy::primitives::utils::format_ether;
use alloy::primitives::{Address, U256};
use std::path::PathBuf;
use std::sync::Mutex;

pub(crate) enum Output {
    /// Output gets printend to stdout immediately when adding a row.
    Stdout,
    /// Output gets written to a CSV at the end of the program.
    Csv {
        file_path: PathBuf,
        data: Mutex<Vec<CsvRow>>,
    },
}

impl Output {
    pub fn new(path: Option<PathBuf>) -> Self {
        match path {
            None => Self::Stdout,
            Some(path) => Self::Csv {
                file_path: path,
                data: Default::default(),
            },
        }
    }

    pub fn add_row(&self, mut row: CsvRow) {
        row.vested_vcow.sort_by_key(|vesting| vesting.owner);
        row.vested_cow.sort_by_key(|vesting| vesting.owner);

        match self {
            Self::Stdout => {
                println!("{row}");
            }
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
            Self::Csv { file_path, data } => {
                Self::write_csv(file_path, data.into_inner().unwrap()).await
            }
        }
    }

    async fn write_csv(path: PathBuf, data: Vec<CsvRow>) {
        // todo implement!()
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
        f.write_fmt(format_args!("{}, {}, {}, {}",
            self.date,
            self.price,
            self.vested_vcow.iter().map(|vesting| format_ether(vesting.amount)).collect::<Vec<_>>().join(", "),
            self.vested_cow.iter().map(|vesting| format_ether(vesting.amount)).collect::<Vec<_>>().join(", ")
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
            price: 0.
        }
    }
}
