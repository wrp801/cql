-- NOTE: If it is a `select *`, then it should be inline with the `from`
select * from employees 
where 
    departmentid in (
        select 
            departmentid 
        from departments 
        where 
            location = 'new york'
    );
