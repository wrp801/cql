select products.name,products.price
,CASE when products.price < 10 then 'cheap' WHEN products.price < 50 THEN 'moderate' else 'expensive' END as price_tier, from products