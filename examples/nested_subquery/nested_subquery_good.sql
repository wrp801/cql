select 
    d.name
    ,d.budget 
from departments d 
where 
    d.id in (
        SELECT 
            e.department_id 
        from employees e 
            where e.salary > (
                    select 
                        avg(emp.salary) 
                    from employees emp
            )
        )
