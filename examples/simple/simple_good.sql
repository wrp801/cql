select
    users.id
    ,users.name
    ,users.email
from users
where
    users.active = 1
