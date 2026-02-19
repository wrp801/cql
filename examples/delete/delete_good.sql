-- FIX: cql is outputting the incorrect format for this
delete from logs 
where 
    logs.created_at < '2023-01-01' 
    and logs.level = 'debug'
