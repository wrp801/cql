with SalesCTE as (
    select
        ProductID
        ,sum(Quantity) as TotalSold
    from OrderDetails
    group by
        ProductID
)
select
    p.ProductName
    ,s.TotalSold
from Products p
inner join SalesCTE s
    on p.ProductID = s.ProductID
where
    s.TotalSold > 100;
