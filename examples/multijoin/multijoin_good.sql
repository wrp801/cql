select 
    c.name,
    o.id,
    p.name,
    oi.quantity 
from customers c 
join orders o 
    on c.id = o.customer_id 
join order_items oi 
    on o.id = oi.order_id 
join products p 
    on oi.product_id = p.id 
where c.active = 1
