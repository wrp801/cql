select
    e.name
    ,e.department_id
    ,e.salary
    ,row_number() over (partition by e.department_id order by e.salary desc) as dept_rank
    ,sum(e.salary) over (partition by e.department_id) as dept_total
from employees e
where
    e.active = 1
    and e.hire_date between '2020-01-01' and '2024-12-31'
order by
    e.department_id
    ,dept_rank
