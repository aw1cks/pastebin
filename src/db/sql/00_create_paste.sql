INSERT INTO paste (title, mime_type, source_ip, request_id, content)
VALUES($1, $2, $3, $4, $5)
RETURNING paste_id, title, mime_type, source_ip, request_id, content
