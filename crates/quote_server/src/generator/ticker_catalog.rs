use std::fs;

use common::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickerCatalog {
    tickers: Vec<String>,
}

impl TickerCatalog {
    pub fn load_from_file(file_path: &str) -> Result<Self, AppError> {
        let file_content = fs::read_to_string(file_path)?;
        let tickers = file_content
            .lines()
            .map(str::trim)
            .filter(|ticker| !ticker.is_empty())
            .map(str::to_uppercase)
            .collect::<Vec<String>>();

        if tickers.is_empty() {
            return Err(AppError::InvalidTicker);
        }

        Ok(Self { tickers })
    }

    pub fn from_list(tickers: Vec<String>) -> Self {
        let normalized_tickers = tickers
            .into_iter()
            .map(|ticker| ticker.to_uppercase())
            .collect();

        Self {
            tickers: normalized_tickers,
        }
    }

    pub fn contains(&self, ticker: &str) -> bool {
        let normalized_ticker = ticker.trim().to_uppercase();
        self.tickers
            .iter()
            .any(|candidate| candidate == &normalized_ticker)
    }

    pub fn all(&self) -> &[String] {
        &self.tickers
    }
}

#[cfg(test)]
mod tests {
    use super::TickerCatalog;

    #[test]
    fn finds_existing_ticker_case_insensitively() {
        let catalog = TickerCatalog::from_list(vec!["AAPL".to_string(), "TSLA".to_string()]);

        assert!(catalog.contains("aapl"));
        assert!(!catalog.contains("msft"));
    }
}
