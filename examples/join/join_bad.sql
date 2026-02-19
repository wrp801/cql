-- BUG: cql is outputting the incorrect format for this. 
/*
    The error is in this block:

    ```
    inner joinOrders o on u.UserID  = o.UserID
    where o.OrderDate  > '2024-01-01';
    ```
    The error is that `Orders` is not spaced after join, the join criteria is not on a new line, and the where criteria is not on a new line

*/
SELECT u.UserID, u.Username, o.OrderID, o.OrderDate FROM Users u INNER JOIN Orders o ON u.UserID = o.UserID WHERE o.OrderDate > '2024-01-01';
