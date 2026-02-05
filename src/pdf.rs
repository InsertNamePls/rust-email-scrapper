use anyhow::{Context, Result};
use pdf_extract::extract_text_from_mem;

pub fn extract_text(pdf_bytes: &[u8]) -> Result<String> {
    let text = extract_text_from_mem(pdf_bytes)
        .context("Failed to extract text from PDF")?;
    
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_text_empty() {
        // Test with invalid PDF data
        let result = extract_text(b"not a pdf");
        assert!(result.is_err());
    }
}
