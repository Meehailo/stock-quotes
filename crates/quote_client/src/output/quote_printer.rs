use common::model::stock_quote::StockQuote;

pub struct QuotePrinter;

impl QuotePrinter {
    pub fn print_quote(stock_quote: &StockQuote) {
        println!("{}", Self::format_quote(stock_quote));
    }

    pub fn print_info(message: &str) {
        println!("{}", Self::format_info(message));
    }

    pub fn print_error(message: &str) {
        eprintln!("{}", Self::format_error(message));
    }

    pub fn format_quote(stock_quote: &StockQuote) -> String {
        format!(
            "ticker={} price={} volume={} timestamp={}",
            stock_quote.ticker, stock_quote.price, stock_quote.volume, stock_quote.timestamp
        )
    }

    pub fn format_info(message: &str) -> String {
        format!("INFO {message}")
    }

    pub fn format_error(message: &str) -> String {
        format!("ERROR {message}")
    }
}

#[cfg(test)]
mod tests {
    use common::model::stock_quote::StockQuote;

    use super::QuotePrinter;

    #[test]
    fn formats_quote_line() {
        let stock_quote = StockQuote::new("AAPL".to_string(), 123.45, 1500, 42);

        assert_eq!(
            QuotePrinter::format_quote(&stock_quote),
            "ticker=AAPL price=123.45 volume=1500 timestamp=42"
        );
    }

    #[test]
    fn formats_info_line() {
        assert_eq!(QuotePrinter::format_info("connected"), "INFO connected");
    }
}
