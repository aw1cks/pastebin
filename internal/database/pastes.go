package database

import (
	"context"
	"database/sql"
	"errors"
	"net/netip"

	"github.com/google/uuid"
)

type Paste struct {
	SourceIp netip.Addr

	Title    string `json:"title"`
	MimeType string `json:"mime_type"`

	Content string

	Id        uuid.UUID
	RequestId uuid.UUID
}

func (p *Paste) Create(ctx context.Context, db *sql.DB) error {
	const query = `INSERT INTO pastes(
		title, mime_type, source_ip, request_id, content
	)
	VALUES($1, $2, $3, $4, $5)
	RETURNING id;`
	row := db.QueryRowContext(
		ctx, query,
		p.Title,
		p.MimeType,
		p.SourceIp,
		p.RequestId,
		p.Content,
	)

	var id uuid.NullUUID
	err := row.Scan(&id)
	if err != nil {
		return err
	}

	if !id.Valid {
		return errors.New("No UUID returned. Did the INSERT succceed?")
	}

	p.Id = id.UUID
	return nil
}

func (p *Paste) Read(ctx context.Context, db *sql.DB) error {
	const query = `SELECT title, mime_type, content FROM pastes WHERE id = $1;`
	row := db.QueryRowContext(ctx, query, p.Id)

	var title, mimeType, content string
	err := row.Scan(&title, &mimeType, &content)
	if err != nil {
		return err
	}

	p.Title = title
	p.MimeType = mimeType
	p.Content = content
	return nil
}

func (p *Paste) Update() error {
	return errors.New("Update not implemented")
}

func (p *Paste) Delete(ctx context.Context, db *sql.DB) error {
	const query = `DELETE FROM pastes WHERE id = $1;`
	_, err := db.ExecContext(ctx, query, p.Id)
	return err
}
