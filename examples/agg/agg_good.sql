select 
    orders.customer_id
    ,count(orders.id) as order_count
    ,sum(orders.total) as total_spent 
from orders 
group by 
    orders.customer_id 
having 
    count(orders.id) > 5
