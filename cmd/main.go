package main

import (
	"database/sql"
	"fmt"
	"log"
	"net/http"
	"os"

	_ "github.com/jackc/pgx/v5/stdlib"

	"github.com/aw1cks/pastebin/internal/web"
)

func main() {
	db, err := sql.Open("pgx", os.Getenv("PASTEBIN_DB"))
	if err != nil {
		fmt.Fprintf(os.Stderr, "Unable to connect to database: %v\n", err)
		os.Exit(1)
	}
	defer db.Close()

	if err := db.Ping(); err != nil {
		log.Fatal(err)
	}

	handler := web.NewHandler(db)
	http.HandleFunc("/paste/", handler.PasteCreate)
	http.ListenAndServe("127.0.0.1:8080", nil)
}
