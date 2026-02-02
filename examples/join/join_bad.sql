SELECT u.UserID, u.Username, o.OrderID, o.OrderDate FROM Users u INNER JOIN Orders o ON u.UserID = o.UserID WHERE o.OrderDate > '2024-01-01';
