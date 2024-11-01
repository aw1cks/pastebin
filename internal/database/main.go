package database

import (
	"database/sql"

	_ "github.com/jackc/pgx/v5/stdlib"
)

const DbDriver = "pgx"

type Database struct {
	ConnectionString string;
}

func (d Database) Connect() (*sql.DB, error) {
	db, err := sql.Open(DbDriver, d.ConnectionString)
	if err != nil {
		return nil, err
	}

	err = db.Ping()
	if err != nil {
		return nil, err
	}

	return db, nil
}
