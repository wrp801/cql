UPDATE products 
set 
    products.price = products.price * 1.1
    ,products.updated_at = now() 
where 
    products.category_id = 5
