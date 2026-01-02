#!/bin/bash

# Database configuration from .env or defaults
DB_HOST="${DB_HOST:-127.0.0.1}"
DB_PORT="${DB_PORT:-3306}"
DB_NAME="${DB_NAME:-rocketcart}"
DB_USER="${DB_USER:-root}"
DB_PASS="${DB_PASS:-root}"

# Path to SQL script
SQL_FILE="script.sql"

# Check if SQL file exists
if [ ! -f "$SQL_FILE" ]; then
    echo "Error: SQL file '$SQL_FILE' not found."
    exit 1
fi

echo "Connecting to MySQL database '$DB_NAME' on $DB_HOST:$DB_PORT..."

# Execute SQL script
mariadb -h "$DB_HOST" -P "$DB_PORT" -u "$DB_USER" -p"$DB_PASS" "$DB_NAME" < "$SQL_FILE"

if [ $? -eq 0 ]; then
    echo "Database migration completed successfully."
else
    echo "Error: Failed to execute migration script."
    exit 1
fi
