package main

import (
	"log"
	"net/http"
	"os"

	"github.com/gorilla/mux"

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

	router := mux.NewRouter()
	handler := web.NewHandler(db)

	router.HandleFunc("/paste", handler.PasteCreatePOST).Methods(http.MethodPost)
	router.HandleFunc("/paste/{filename}", handler.PasteCreatePUT).Methods(http.MethodPut)
	router.HandleFunc("/paste/{id}", handler.PasteRead).Methods(http.MethodGet)
	router.HandleFunc("/paste/{id}", handler.PasteUpdate).Methods(http.MethodPatch)
	router.HandleFunc("/paste/{id}", handler.PasteDelete).Methods(http.MethodDelete)

	http.ListenAndServe("127.0.0.1:8080", router)
}
