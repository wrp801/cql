with active_users as (
    select 
        u.id
        ,u.name 
    from users u 
    where 
        u.status = 'active'
),
recent_orders as (
    select 
        o.user_id
        ,o.total
        ,o.created_at 
    from orders o 
    where 
        o.created_at > '2024-01-01'
)
select 
    active_users.name
    ,recent_orders.total 
from active_users 
join recent_orders 
    on active_users.id = recent_orders.user_id
