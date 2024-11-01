package web

import (
	"context"
	"errors"
	"io"
	"mime"
	"net"
	"net/http"
	"net/netip"
	"path/filepath"
	"strings"

	"github.com/google/uuid"
	"github.com/gorilla/mux"

	"github.com/aw1cks/pastebin/internal/database"
)

func getMimeType(filename string) string {
	// Get extension and convert to lowercase
	ext := strings.ToLower(filepath.Ext(filename))

	// First try the standard mime package
	mimeType := mime.TypeByExtension(ext)
	if mimeType != "" {
		return mimeType
	}

	// Fallback for common types that might not be in the mime package
	commonTypes := map[string]string{
		".txt":  "text/plain",
		".csv":  "text/csv",
		".json": "application/json",
		".pdf":  "application/pdf",
		".jpg":  "image/jpeg",
		".jpeg": "image/jpeg",
		".png":  "image/png",
		".gif":  "image/gif",
		".svg":  "image/svg+xml",
		".mp4":  "video/mp4",
		".mp3":  "audio/mpeg",
		".wav":  "audio/wav",
		".xlsx": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
		".docx": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
		".zip":  "application/zip",
	}

	if mimeType, ok := commonTypes[ext]; ok {
		return mimeType
	}

	// Default to binary if type cannot be determined
	return "application/octet-stream"
}

// extractClientIP gets the client's IP address from various headers and converts it to netip.Addr
func extractClientIP(r *http.Request) (netip.Addr, error) {
	// Try X-Forwarded-For header first
	forwardedFor := r.Header.Get("X-Forwarded-For")
	if forwardedFor != "" {
		// Get the first IP in the list
		ips := strings.Split(forwardedFor, ",")
		ip := strings.TrimSpace(ips[0])
		return netip.ParseAddr(ip)
	}

	// Try X-Real-IP header next
	if realIP := r.Header.Get("X-Real-IP"); realIP != "" {
		return netip.ParseAddr(realIP)
	}

	// Fall back to RemoteAddr
	// RemoteAddr includes port, so we need to strip it
	host, _, err := net.SplitHostPort(r.RemoteAddr)
	if err != nil {
		// If SplitHostPort fails, try parsing RemoteAddr directly
		// (it might not have a port)
		return netip.ParseAddr(r.RemoteAddr)
	}
	return netip.ParseAddr(host)
}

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

	paste.Create(context.TODO(), h.db)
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
		http.Error(w, err.Error(), http.StatusBadRequest)
	}

	w.Write([]byte(paste.Content))
}

func (h *Handler) PasteUpdate(w http.ResponseWriter, r *http.Request) {
	http.Error(w, "Pastes cannot be updated in-place", http.StatusMethodNotAllowed)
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
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	w.Write([]byte("OK\n"))
}
