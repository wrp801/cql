-- BUG: cql is outputting the incorrect format for this
/*
with active_users as (
    select
        u.id
        ,u.name
        ,
    from users u
    where u.status  = 'active')recent_orders as ( --this CTE definition should be on a new line
        select
            o.user_id
            ,o.total
            ,o.created_at
        from orders o
        where o.created_at  > '2024-01-01')        select --this should be on a new line
            active_users.name
            ,recent_orders.total
        from active_users
        join recent_orders
            on active_users.id  = recent_orders.user_id
*/
WITH active_users as (select u.id,u.name, from users u where u.status = 'active')
,recent_orders AS (SELECT o.user_id,o.total,o.created_at from orders o WHERE o.created_at > '2024-01-01')
select active_users.name,recent_orders.total FROM active_users join recent_orders on active_users.id = recent_orders.user_id
