select 
    u.userid
    ,u.username
    ,o.orderid
    ,o.orderdate 
from users u 
    inner join orders o 
        on u.userid = o.userid 
where 
    o.orderdate > '2024-01-01';
