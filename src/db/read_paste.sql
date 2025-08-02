SELECT
    paste_id,
    title,
    mime_type,
    source_ip,
    request_id,
    content
FROM paste
WHERE paste_id = $1
