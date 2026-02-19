select 
    e.name
    ,e.email
    ,'employee' as type 
from employees e 
where 
    e.active = 1
union all
select 
    c.name
    ,c.email
    ,'contractor' as type
from contractors c 
where 
    c.active = 1
