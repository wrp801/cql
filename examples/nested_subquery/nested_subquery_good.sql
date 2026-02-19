select 
    d.name
    ,d.budget 
FROM departments d 
where 
    d.id in (
        SELECT 
            e.department_id 
        from employees e 
            WHERE e.salary > (
                    select 
                        avg(emp.salary) 
                    from employees emp
            )
        )
