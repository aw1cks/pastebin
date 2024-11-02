package web

import (
	"context"
	"errors"
	"io"
	"net/http"

	"github.com/google/uuid"
	"github.com/gorilla/mux"

	"github.com/aw1cks/pastebin/internal/database"
)

func getPasteId(r *http.Request) (string, error) {
	params := mux.Vars(r)

	id, ok := params["id"]
	if ok {
		return id, nil
	}

	return "", errors.New("Paste ID required")
}

func (h *Handler) PasteCreatePUT(w http.ResponseWriter, r *http.Request) {
	params := mux.Vars(r)

	sourceIp, _ := extractClientIP(r)

	filename, ok := params["filename"]
	if !ok {
		http.Error(w, "Paste filename required", http.StatusBadRequest)
		return
	}

	mimeType := getMimeType(filename)

	bytedata, _ := io.ReadAll(r.Body)
	content := string(bytedata)

	paste := database.Paste{
		Title:    filename,
		MimeType: mimeType,
		SourceIp: sourceIp,
		Content:  content,
	}

	err := paste.Create(context.TODO(), h.db)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	w.WriteHeader(http.StatusCreated)
	w.Write([]byte(paste.Id.String() + "\n"))
}

func (h *Handler) PasteRead(w http.ResponseWriter, r *http.Request) {
	id, err := getPasteId(r)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	uuid, err := uuid.Parse(id)
	if err != nil {
		http.Error(w, "Invalid ID", http.StatusBadRequest)
		return
	}
	paste := database.Paste{Id: uuid}

	err = paste.Read(context.TODO(), h.db)
	if err != nil {
		http.Error(w, err.Error(), http.StatusNotFound)
	}

	w.Write([]byte(paste.Content))
}

func (h *Handler) PasteUpdate(w http.ResponseWriter, r *http.Request) {
	http.Error(w, "Pastes cannot be updated in-place", http.StatusNotImplemented)
}

func (h *Handler) PasteDelete(w http.ResponseWriter, r *http.Request) {
	id, err := getPasteId(r)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	uuid, err := uuid.Parse(id)
	if err != nil {
		http.Error(w, "Invalid ID", http.StatusBadRequest)
		return
	}

	paste := database.Paste{Id: uuid}
	err = paste.Delete(context.TODO(), h.db)
	if err != nil {
		http.Error(w, err.Error(), http.StatusNotFound)
		return
	}

	w.WriteHeader(http.StatusNoContent)
	w.Write([]byte("OK\n"))
}
