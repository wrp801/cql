-- BUG: cql is outputting the incorrect format for this
DELETE from logs where logs.created_at < '2023-01-01' AND logs.level = 'debug'
