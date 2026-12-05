use super::util;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Price {
    pub input: f64,
    pub cache_read: f64,
    pub output: f64,
}

pub fn defaults() -> BTreeMap<String, Price> {
    let deepseek = Price {
        input: 2.0,
        cache_read: 0.2,
        output: 3.0,
    };
    [
        ("deepseek-chat".into(), deepseek),
        ("deepseek-reasoner".into(), deepseek),
        ("*".into(), Price::default()),
    ]
    .into()
}

pub fn key(model: &Value) -> String {
    format!("{}/{}", util::s(model, "provider"), util::s(model, "model"))
}

pub fn for_model(model: &Value, prices: &BTreeMap<String, Price>) -> Price {
    let name = util::s(model, "model");
    prices
        .get(&key(model))
        .or_else(|| prices.get(name))
        .or_else(|| {
            if name.to_lowercase().starts_with("deepseek") {
                prices.get("deepseek-chat")
            } else {
                prices.get("*")
            }
        })
        .copied()
        .unwrap_or_default()
}

pub fn cost(model: &Value, price: Price) -> Option<f64> {
    let valid = [price.input, price.cache_read, price.output]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0);
    if !valid || price.input + price.cache_read + price.output <= 0.0 {
        return None;
    }
    Some(
        (util::f(model, "input") * price.input
            + util::f(model, "cacheRead") * price.cache_read
            + util::f(model, "output") * price.output)
            / 1_000_000.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pricing_is_per_provider_and_never_prices_unknown_models_as_deepseek() {
        let model = json!({"provider":"a","model":"other","input":1_000_000,"cacheRead":500_000,"output":200_000});
        let mut prices = defaults();
        assert_eq!(cost(&model, for_model(&model, &prices)), None);
        prices.insert(
            key(&model),
            Price {
                input: 2.0,
                cache_read: 0.2,
                output: 3.0,
            },
        );
        assert_eq!(cost(&model, for_model(&model, &prices)), Some(2.7));
        let other = json!({"provider":"b","model":"other","input":1_000_000});
        assert_eq!(cost(&other, for_model(&other, &prices)), None);
        assert!(cost(
            &model,
            Price {
                input: -1.0,
                ..Price::default()
            }
        )
        .is_none());
    }
}
