use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite, SqlitePool};
use tracing::info;

use crate::llm::BankStatementData;

pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        info!("Connecting to database: {}", database_url);
        let pool = SqlitePool::connect(database_url)
            .await
            .context("Failed to connect to database")?;

        Ok(Database { pool })
    }

    pub async fn migrate(&self) -> Result<()> {
        info!("Running database migrations");
        
        // Create statements table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS statements (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                account_number TEXT,
                bank_name TEXT,
                statement_date TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .context("Failed to create statements table")?;

        // Create transactions table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS transactions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                statement_id INTEGER,
                date TEXT NOT NULL,
                description TEXT NOT NULL,
                amount REAL NOT NULL,
                transaction_type TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (statement_id) REFERENCES statements(id)
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .context("Failed to create transactions table")?;

        info!("Database migrations completed");
        Ok(())
    }

    pub async fn store_transaction(&self, data: &BankStatementData) -> Result<()> {
        // Insert statement
        let result = sqlx::query(
            r#"
            INSERT INTO statements (account_number, bank_name, statement_date)
            VALUES (?, ?, ?)
            "#,
        )
        .bind(&data.account_number)
        .bind(&data.bank_name)
        .bind(&data.statement_date)
        .execute(&self.pool)
        .await
        .context("Failed to insert statement")?;

        let statement_id = result.last_insert_rowid();

        // Insert all transactions
        for transaction in &data.transactions {
            sqlx::query(
                r#"
                INSERT INTO transactions (statement_id, date, description, amount, transaction_type)
                VALUES (?, ?, ?, ?, ?)
                "#,
            )
            .bind(statement_id)
            .bind(&transaction.date)
            .bind(&transaction.description)
            .bind(transaction.amount)
            .bind(&transaction.transaction_type)
            .execute(&self.pool)
            .await
            .context("Failed to insert transaction")?;
        }

        info!("Stored statement with {} transactions", data.transactions.len());
        Ok(())
    }
}
