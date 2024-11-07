package web

import (
	"bytes"
	"context"
	"errors"
	"io"
	"net/http"

	"github.com/google/uuid"
	"github.com/gorilla/mux"

	"github.com/aw1cks/pastebin/internal/database"
)

const maxFilename = 512
const maxFileSize = 32 << 20 // 32MB
const maxBodySize = maxFilename + maxFileSize

func getPasteId(r *http.Request) (string, error) {
	params := mux.Vars(r)

	id, ok := params["id"]
	if ok {
		return id, nil
	}

	return "", errors.New("Paste ID required")
}

func (h *Handler) PasteCreatePOST(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, maxBodySize)

	err := r.ParseMultipartForm(maxFileSize)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	file, header, err := r.FormFile("file")
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	defer file.Close()

	buf := new(bytes.Buffer)
	_, err = io.Copy(buf, file)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	content := buf.String()

	title := r.FormValue("title")
	if title == "" {
		title = header.Filename
	}

	mimeType := r.FormValue("mime-type")
	if mimeType == "" {
		mimeType, err = getMimeType(title)
	} else {
		mimeType, err = validateMimeType(mimeType)
	}
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	sourceIp, _ := extractClientIP(r)
	paste := database.Paste{
		Title:    title,
		MimeType: mimeType,
		SourceIp: sourceIp,
		Content:  content,
	}

	err = paste.Create(context.TODO(), h.db)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	w.WriteHeader(http.StatusCreated)
	w.Write([]byte(paste.Id.String() + "\n"))
}

func (h *Handler) PasteCreatePUT(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, maxFileSize)

	params := mux.Vars(r)

	sourceIp, _ := extractClientIP(r)

	filename, ok := params["filename"]
	if !ok {
		http.Error(w, "Paste filename required", http.StatusBadRequest)
		return
	}

	mimeType, err := getMimeType(filename)
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	buf := new(bytes.Buffer)
	_, err = io.Copy(buf, r.Body)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	content := buf.String()

	paste := database.Paste{
		Title:    filename,
		MimeType: mimeType,
		SourceIp: sourceIp,
		Content:  content,
	}

	err = paste.Create(context.TODO(), h.db)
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
	// TODO: implement PATCH functionality?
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
}
