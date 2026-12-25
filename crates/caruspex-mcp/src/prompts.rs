//! Ready questions a program can offer in its menu.

use serde_json::{Map, Value, json};

use crate::clean::from_car;

pub fn list() -> Value {
    json!([
        {
            "name": "check_my_car",
            "title": "Check my car",
            "description": "Connects to the car, reads fault codes and readiness, runs the health check and says in plain words what to do.",
            "arguments": [{
                "name": "adapter",
                "description": "An adapter id such as serial:COM5, or demo for the built-in demo car. Left out: the adapters are listed first.",
                "required": false
            }]
        },
        {
            "name": "explain_this_code",
            "title": "Explain a fault code",
            "description": "Explains a fault code without a car.",
            "arguments": [
                {"name": "code", "description": "The code, for example P0301", "required": true},
                {"name": "brand", "description": "The brand of the car", "required": false}
            ]
        }
    ])
}

/// The messages of one prompt, or `Err` with the reason.
pub fn get(name: &str, arguments: &Map<String, Value>) -> Result<Value, String> {
    let argument = |key: &str| {
        arguments
            .get(key)
            .and_then(Value::as_str)
            .map(from_car)
            .unwrap_or_default()
    };
    let text = match name {
        "check_my_car" => {
            let adapter = argument("adapter");
            let first = if adapter.is_empty() {
                "List the adapters, ask me which one to use if it is not clear, and connect.".into()
            } else {
                format!("Connect to the adapter \"{adapter}\".")
            };
            format!(
                "Please check my car with Caruspex. The car is parked. {first} Then say which car it is, read the fault codes and the readiness, and run the health check. Tell me in plain words what you found, what is urgent, what can wait, and what I can check myself. Keep what was measured apart from what you only assume. Disconnect at the end."
            )
        }
        "explain_this_code" => {
            let code = argument("code");
            if code.is_empty() {
                return Err("The argument code is missing".into());
            }
            let brand = argument("brand");
            let car = if brand.is_empty() {
                String::new()
            } else {
                format!(" of the brand {brand}")
            };
            format!(
                "Please look up the fault code {code}{car} with Caruspex and explain it in plain words: what it means, whether I can keep driving, the usual causes, and what I can check myself before I pay for parts."
            )
        }
        _ => return Err("There is no such prompt".into()),
    };
    Ok(json!([{"role": "user", "content": {"type": "text", "text": text}}]))
}
