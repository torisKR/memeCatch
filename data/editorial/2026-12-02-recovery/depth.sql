select json_build_object('short_id', m.short_id, 'title', m.title, 'status', m.moderation_status, 'description', m.description, 'origin', m.origin,
  'usage_note', m.usage_note, 'caution', m.caution, 'usage_examples', m.usage_examples,
  'sources', (select json_agg(json_build_object('source_url', s.source_url, 'hidden_from_public', s.hidden_from_public)) from meme_sources s where s.meme_id = m.id),
  'contents', (select json_agg(json_build_object('availability', c.availability, 'moderation_status', c.moderation_status, 'platform', c.platform, 'type', c.type, 'content_id', c.content_id, 'url', c.url)) from meme_contents c where c.meme_id = m.id),
  'tag_count', (select count(*) from meme_tags_map t where t.meme_id = m.id))
from memes m where m.short_id = any(string_to_array(:'ids', ','));
