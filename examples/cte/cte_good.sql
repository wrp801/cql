with salescte as (
    select 
        productid 
        ,sum(quantity) as totalsold 
    from orderdetails 
    group by 
        productid
) 

select 
    p.productname 
    ,s.totalsold 
from products p 
inner join salescte s 
    on p.productid = s.productid 
where 
    s.totalsold > 100;
