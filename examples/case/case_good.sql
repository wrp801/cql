select 
    products.name
    ,products.price
    ,case 
        when products.price < 10 then 'cheap' 
        when products.price < 50 then 'moderate' 
        else 'expensive' 
    end as price_tier 

from products
