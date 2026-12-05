set nocount on
go
-- top orders
select top 10
    [Order ID]
    ,o.Total
from dbo.[Orders] o with (nolock)
where
    o.Total > 100
order by
    o.Total desc
go
