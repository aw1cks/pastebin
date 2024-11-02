package web

import (
	"database/sql"
	"mime"
	"net"
	"net/http"
	"net/netip"
	"path/filepath"
	"strings"
)

type Handler struct {
	db *sql.DB
}

func NewHandler(db *sql.DB) *Handler {
	return &Handler{
		db: db,
	}
}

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
