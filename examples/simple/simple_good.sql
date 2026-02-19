select 
    users.id
    ,users.name
    ,users.email 
FROM users 
where 
    users.active = 1
