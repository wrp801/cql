select
    u.UserID
    ,u.Username
    ,o.OrderID
    ,o.OrderDate
from Users u
inner join Orders o
    on u.UserID = o.UserID
where
    o.OrderDate > '2024-01-01';
