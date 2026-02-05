use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::config::LlmConfig;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BankStatementData {
    pub account_number: Option<String>,
    pub bank_name: Option<String>,
    pub statement_date: Option<String>,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub date: String,
    pub description: String,
    pub amount: f64,
    pub transaction_type: String, // "debit" or "credit"
}

#[derive(Serialize)]
struct LlmRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct LlmResponse {
    response: String,
}

pub async fn parse_bank_statement(text: &str, config: &LlmConfig) -> Result<BankStatementData> {
    let client = Client::new();
    
    let prompt = format!(
        r#"You are a financial data extraction assistant. Extract bank statement information from the following text and return ONLY valid JSON with no additional text.

Required JSON format:
{{
  "account_number": "string or null",
  "bank_name": "string or null",
  "statement_date": "string or null",
  "transactions": [
    {{
      "date": "YYYY-MM-DD",
      "description": "transaction description",
      "amount": 0.00,
      "transaction_type": "debit or credit"
    }}
  ]
}}

Bank statement text:
{}

Return ONLY the JSON object, no other text."#,
        text
    );

    let request = LlmRequest {
        model: config.model.clone(),
        prompt,
        stream: false,
    };

    info!("Sending request to LLM at {}", config.endpoint);

    let mut request_builder = client.post(&config.endpoint).json(&request);

    if let Some(api_key) = &config.api_key {
        request_builder = request_builder.header("Authorization", format!("Bearer {}", api_key));
    }

    let response = request_builder
        .send()
        .await
        .context("Failed to send request to LLM")?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        anyhow::bail!("LLM request failed with status {}: {}", status, error_text);
    }

    let llm_response: LlmResponse = response
        .json()
        .await
        .context("Failed to parse LLM response")?;

    info!("Received response from LLM");

    // Parse the JSON response from LLM
    let parsed_data: BankStatementData = serde_json::from_str(&llm_response.response)
        .context("Failed to parse bank statement data from LLM response")?;

    Ok(parsed_data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bank_statement_data_serialization() {
        let data = BankStatementData {
            account_number: Some("1234567890".to_string()),
            bank_name: Some("Test Bank".to_string()),
            statement_date: Some("2024-01-01".to_string()),
            transactions: vec![
                Transaction {
                    date: "2024-01-01".to_string(),
                    description: "Test transaction".to_string(),
                    amount: 100.0,
                    transaction_type: "debit".to_string(),
                }
            ],
        };

        let json = serde_json::to_string(&data).unwrap();
        let parsed: BankStatementData = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.account_number, data.account_number);
    }
}
