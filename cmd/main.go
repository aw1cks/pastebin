package main

import (
	"log"
	"net/http"
	"os"

	"github.com/aw1cks/pastebin/internal/database"
	"github.com/aw1cks/pastebin/internal/web"
)

func main() {
	db, err := database.Database{
		ConnectionString: os.Getenv("PASTEBIN_DB"),
	}.Connect()
	if err != nil {
		log.Fatalf("Unable to connect to database: %+v\n", err)
	}

	defer db.Close()

	handler := web.NewHandler(db)
	http.HandleFunc("/paste/", handler.PasteCreate)
	http.ListenAndServe("127.0.0.1:8080", nil)
}
