WITH active_users as (select u.id,u.name, from users u where u.status = 'active')
,recent_orders AS (SELECT o.user_id,o.total,o.created_at from orders o WHERE o.created_at > '2024-01-01')
select active_users.name,recent_orders.total FROM active_users join recent_orders on active_users.id = recent_orders.user_id
