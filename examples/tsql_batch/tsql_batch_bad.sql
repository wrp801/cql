SET NOCOUNT ON
GO
-- top orders
SELECT TOP 10 [Order ID], o.Total FROM dbo.[Orders] o WITH (NOLOCK) WHERE o.Total > 100 ORDER BY o.Total DESC
GO
