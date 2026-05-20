use std::collections::HashMap;

use common::model::stock_quote::StockQuote;
use rand::Rng;

use crate::generator::price_model::PriceModel;
use crate::generator::ticker_catalog::TickerCatalog;

pub struct QuoteGenerator {
    last_prices_by_ticker: HashMap<String, f64>,
    ticker_catalog: TickerCatalog,
}

impl QuoteGenerator {
    pub fn new(ticker_catalog: TickerCatalog) -> Self {
        Self {
            last_prices_by_ticker: HashMap::new(),
            ticker_catalog,
        }
    }

    pub fn seed_initial_prices(&mut self) {
        let mut rng = rand::thread_rng();
        for ticker in self.ticker_catalog.all() {
            let initial_price = rng.gen_range(50.0..=300.0);
            self.last_prices_by_ticker
                .insert(ticker.clone(), initial_price);
        }
    }

    pub fn generate_quote(&mut self, ticker: &str) -> Option<StockQuote> {
        let previous_price = self.last_prices_by_ticker.get(ticker).copied()?;
        let next_price = PriceModel::next_price(previous_price);

        self.last_prices_by_ticker
            .insert(ticker.to_string(), next_price);

        Some(StockQuote::new(
            ticker.to_string(),
            next_price,
            PriceModel::generate_volume(ticker),
            PriceModel::current_timestamp(),
        ))
    }

    pub fn generate_batch(&mut self) -> Vec<StockQuote> {
        let tickers = self.ticker_catalog.all().to_vec();

        tickers
            .into_iter()
            .filter_map(|ticker| self.generate_quote(&ticker))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::QuoteGenerator;
    use crate::generator::ticker_catalog::TickerCatalog;

    #[test]
    fn generates_quote_for_seeded_ticker() {
        let ticker_catalog = TickerCatalog::from_list(vec!["AAPL".to_string()]);
        let mut generator = QuoteGenerator::new(ticker_catalog);
        generator.seed_initial_prices();

        let quote = generator.generate_quote("AAPL").unwrap();

        assert_eq!(quote.ticker, "AAPL");
        assert!(quote.price > 0.0);
        assert!(quote.volume > 0);
    }

    #[test]
    fn returns_none_for_unknown_ticker() {
        let ticker_catalog = TickerCatalog::from_list(vec!["AAPL".to_string()]);
        let mut generator = QuoteGenerator::new(ticker_catalog);
        generator.seed_initial_prices();

        let quote = generator.generate_quote("TSLA");

        assert!(quote.is_none());
    }

    #[test]
    fn generates_batch_for_all_seeded_tickers() {
        let ticker_catalog = TickerCatalog::from_list(vec!["AAPL".to_string(), "TSLA".to_string()]);
        let mut generator = QuoteGenerator::new(ticker_catalog);
        generator.seed_initial_prices();

        let batch = generator.generate_batch();

        assert_eq!(batch.len(), 2);
    }
}
