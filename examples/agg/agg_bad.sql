SELECT orders.customer_id,count(orders.id) as order_count
,sum(orders.total) as total_spent, FROM orders GROUP by orders.customer_id having count(orders.id) > 5