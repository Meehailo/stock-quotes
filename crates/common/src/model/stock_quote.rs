use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct StockQuote {
    pub ticker: String,
    pub price: f64,
    pub volume: u32,
    pub timestamp: u64,
}

impl StockQuote {
    pub fn new(ticker: String, price: f64, volume: u32, timestamp: u64) -> Self {
        Self {
            ticker,
            price,
            volume,
            timestamp,
        }
    }

    pub fn validate(&self) -> Result<(), AppError> {
        if self.ticker.trim().is_empty() {
            return Err(AppError::InvalidQuote);
        }

        if !self.price.is_finite() || self.price <= 0.0 {
            return Err(AppError::InvalidQuote);
        }

        if self.volume == 0 {
            return Err(AppError::InvalidQuote);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::StockQuote;
    use crate::error::AppError;

    #[test]
    fn validates_correct_quote() {
        let quote = StockQuote::new("AAPL".to_string(), 123.45, 100, 42);

        assert_eq!(quote.validate(), Ok(()));
    }

    #[test]
    fn rejects_non_positive_price() {
        let quote = StockQuote::new("AAPL".to_string(), 0.0, 100, 42);

        assert_eq!(quote.validate(), Err(AppError::InvalidQuote));
    }

    #[test]
    fn rejects_zero_volume() {
        let quote = StockQuote::new("AAPL".to_string(), 10.0, 0, 42);

        assert_eq!(quote.validate(), Err(AppError::InvalidQuote));
    }
}
