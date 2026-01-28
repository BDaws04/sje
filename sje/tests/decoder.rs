use sje_derive::Decoder;

#[derive(Decoder)]
#[sje(object)]
#[allow(dead_code)]
pub struct Trade {
    #[sje(rename = "e", len = 5)]
    event_type: String,
    #[sje(rename = "E", len = 13)]
    event_time: u64,
    #[sje(rename = "s")]
    symbol: String,
    #[sje(rename = "t", len = 10)]
    trade_id: u64,
    #[sje(rename = "p")]
    price: String,
    #[sje(rename = "q")]
    quantity: String,
    #[sje(rename = "b", len = 11)]
    buyer_order_id: u64,
    #[sje(rename = "a", len = 11)]
    seller_order_id: u64,
    #[sje(rename = "T", len = 13)]
    transaction_time: u64,
    #[sje(rename = "m")]
    is_buyer_maker: bool,
}

#[derive(Decoder)]
#[sje(object)]
#[allow(dead_code)]
pub struct AggTrade {
    #[sje(rename = "e", len = 8)]
    event_type: String,
    #[sje(rename = "E", len = 13)]
    event_time: u64,
    #[sje(rename = "s")]
    symbol: String,
    #[sje(rename = "t", len = 10)]
    trade_id: u64,
    #[sje(rename = "p")]
    price: String,
    #[sje(rename = "q")]
    quantity: String,
    #[sje(rename = "b", len = 11)]
    buyer_order_id: u64,
    #[sje(rename = "a", len = 11)]
    seller_order_id: u64,
    #[sje(rename = "T", len = 13)]
    transaction_time: u64,
    #[sje(rename = "m")]
    is_buyer_maker: bool,
}

#[derive(Decoder, Debug)]
#[sje(object)]
#[allow(dead_code)]
struct ListenKeyExpired {
    #[sje(rename = "e", len = 16, offset = 1)]
    event_type: String,
    #[sje(rename = "E", ty = "string", len = 13, offset = 1)]
    event_time: u64,
    #[sje(rename = "listenKey", offset = 1)]
    listen_key: String,
}

#[cfg(test)]
mod tests {
    use crate::{AggTradeDecoder, ListenKeyExpiredDecoder, Trade, TradeDecoder};
    use sje_derive::Decoder;
    use std::str::from_utf8_unchecked;

    #[test]
    fn should_decode_trade() {
        let trade = TradeDecoder::decode(br#"{"e":"trade","E":1705085312569,"s":"BTCUSDT","t":3370034463,"p":"43520.00000000","q":"0.00022000","b":24269765071,"a":24269767699,"T":1705085312568,"m":true,"M":true}"#).unwrap();
        assert_eq!("trade", trade.event_type());
        assert_eq!("BTCUSDT", unsafe { from_utf8_unchecked(trade.symbol_as_slice()) });
        assert_eq!("BTCUSDT", trade.symbol_as_str());
        assert_eq!("BTCUSDT", trade.symbol());

        let trade: Trade = trade.into();
        assert_eq!("trade", trade.event_type);
        assert_eq!(1705085312569, trade.event_time);
        assert_eq!("BTCUSDT", trade.symbol);
        assert_eq!(3370034463, trade.trade_id);
        assert_eq!("43520.00000000", trade.price);
        assert_eq!("0.00022000", trade.quantity);
        assert_eq!(24269765071, trade.buyer_order_id);
        assert_eq!(24269767699, trade.seller_order_id);
        assert_eq!(1705085312568, trade.transaction_time);
        assert!(trade.is_buyer_maker);
    }

    #[test]
    fn should_decode_listen_key_expired() {
        let listen_key_expired = ListenKeyExpiredDecoder::decode(br#"{"e": "listenKeyExpired","E": "1743606297156","listenKey": "FdffIUjdfd343DtLMw2tKS87iL2HpYRniDWpkoxWCb4fwP2yzJXalBlBNnz471cE"}"#).unwrap();
        assert_eq!("listenKeyExpired", listen_key_expired.event_type());
        assert_eq!(1743606297156, listen_key_expired.event_time());
        assert_eq!("FdffIUjdfd343DtLMw2tKS87iL2HpYRniDWpkoxWCb4fwP2yzJXalBlBNnz471cE", listen_key_expired.listen_key());
    }

    #[test]
    fn should_decode_agg_trade() {
        let agg_trade = AggTradeDecoder::decode(br#"{"e":"aggTrade","E":1705085312570,"s":"ETHUSDT","a":12345678,"p":"1850.00000000","q":"0.00500000","f":1000001,"l":1000001,"T":1705085312570,"m":false,"M":true}"#).unwrap();
        assert_eq!("aggTrade", agg_trade.event_type());
        assert_eq!("ETHUSDT", agg_trade.symbol());
    }

    #[test]
    fn should_decode_kline_event() {
        #[derive(Decoder)]
        #[sje(object)]
        #[allow(dead_code)]
        struct Kline {
            #[sje(rename = "e")]
            event_type: String,
            #[sje(rename = "E")]
            event_time: u64,
            #[sje(rename = "s")]
            symbol: String,
            #[sje(rename = "k")]
            kline: String,
        }

        let kline_msg =
            KlineDecoder::decode(br#"{"e":"kline","E":1705085313000,"s":"BNBUSDT","k":"simplified"}"#).unwrap();
        assert_eq!("kline", kline_msg.event_type());
        assert_eq!("BNBUSDT", kline_msg.symbol());
        assert_eq!("simplified", kline_msg.kline());
    }

    #[test]
    fn should_decode_24hr_ticker() {
        #[derive(Decoder)]
        #[sje(object)]
        #[allow(dead_code)]
        struct Ticker24hr {
            #[sje(rename = "e")]
            event_type: String,
            #[sje(rename = "E")]
            event_time: u64,
            #[sje(rename = "s")]
            symbol: String,
            #[sje(rename = "c")]
            close_price: String,
            #[sje(rename = "h")]
            high_price: String,
            #[sje(rename = "l")]
            low_price: String,
        }

        let ticker_msg = Ticker24hrDecoder::decode(
            br#"{"e":"24hrTicker","E":1705085314000,"s":"BNBUSDT","c":"350.50","h":"355.00","l":"345.00"}"#,
        )
        .unwrap();
        assert_eq!("24hrTicker", ticker_msg.event_type());
        assert_eq!("BNBUSDT", ticker_msg.symbol());
        assert_eq!("350.50", ticker_msg.close_price());
        assert_eq!("355.00", ticker_msg.high_price());
        assert_eq!("345.00", ticker_msg.low_price());
    }
}
