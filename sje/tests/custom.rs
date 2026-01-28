use sje_derive::Decoder;
use std::str::FromStr;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Price(u64);

impl FromStr for Price {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse().map_err(|_| ())?))
    }
}

#[derive(Decoder)]
#[sje(object)]
#[allow(dead_code)]
pub struct Trade {
    #[sje(rename = "p", ty = "string")]
    price: Price,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_custom_field() {
        let json = r#"{"p":"12345"}"#;
        let trade = TradeDecoder::decode(json.as_bytes()).unwrap();
        assert_eq!(&Price(12345), trade.price_as_lazy_field().get_ref().unwrap());
        assert_eq!(Price(12345), trade.price_as_lazy_field().get().unwrap());
        assert_eq!(Price(12345), trade.price());
    }

    #[test]
    fn should_parse_zero_price() {
        let json = r#"{"p":"0"}"#;
        let trade = TradeDecoder::decode(json.as_bytes()).unwrap();
        assert_eq!(Price(0), trade.price());
    }

    #[test]
    fn should_parse_large_price() {
        let json = r#"{"p":"9876543210"}"#;
        let trade = TradeDecoder::decode(json.as_bytes()).unwrap();
        assert_eq!(Price(9876543210), trade.price());
    }

    #[test]
    fn should_handle_multiple_trades() {
        let trades_json = [
            r#"{"p":"100"}"#,
            r#"{"p":"200"}"#,
            r#"{"p":"300"}"#,
        ];

        for (i, json) in trades_json.iter().enumerate() {
            let trade = TradeDecoder::decode(json.as_bytes()).unwrap();
            assert_eq!(Price(((i + 1) * 100) as u64), trade.price());
        }
    }

    #[test]
    fn should_parse_price_with_leading_zeros() {
        let json = r#"{"p":"000012345"}"#;
        let trade = TradeDecoder::decode(json.as_bytes()).unwrap();
        assert_eq!(Price(12345), trade.price());
    }
}
