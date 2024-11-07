package web

import (
	"errors"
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

// Fallback for common types that might not be in the mime package
var commonMimeTypes = map[string]string{
	".txt":  "text/plain",
	".csv":  "text/csv",
	".json": "application/json",
}

func validateMimeType(mimeType string) (string, error) {
	var err error
	typeWithEncoding := mime.FormatMediaType(mimeType, map[string]string{"charset": "utf-8"})
	if typeWithEncoding == "" {
		err = errors.New("Invalid MIME type")
	}
	// TODO: whitelist types
	// also consider https://github.com/gabriel-vasile/mimetype

	return typeWithEncoding, err
}

func getMimeType(filename string) (string, error) {
	extension := strings.ToLower(filepath.Ext(filename))
	mimeType := mime.TypeByExtension(extension)

	// See if we can match against our fallback
	if mimeType == "" {
		mimeType = commonMimeTypes[extension]	
	}
	// If we still didn't get a match, fallback to binary
	if mimeType == "" {
		mimeType = "application/octet-stream"
	}

	return validateMimeType(mimeType)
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
