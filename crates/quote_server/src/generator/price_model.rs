use rand::Rng;

pub struct PriceModel;

impl PriceModel {
    pub fn next_price(previous_price: f64) -> f64 {
        let mut rng = rand::thread_rng();
        let price_delta_ratio = rng.gen_range(-0.05..=0.05);
        let candidate_price = previous_price * (1.0 + price_delta_ratio);

        candidate_price.max(1.0)
    }

    pub fn generate_volume(ticker: &str) -> u32 {
        let mut rng = rand::thread_rng();
        match ticker {
            "AAPL" | "MSFT" | "TSLA" => rng.gen_range(1_000..=6_000),
            _ => rng.gen_range(100..=1_100),
        }
    }

    pub fn current_timestamp() -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};

        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_millis() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::PriceModel;

    #[test]
    fn never_generates_price_below_one() {
        let next_price = PriceModel::next_price(0.5);

        assert!(next_price >= 1.0);
    }

    #[test]
    fn generates_positive_volume() {
        let volume = PriceModel::generate_volume("AAPL");

        assert!(volume > 0);
    }
}
