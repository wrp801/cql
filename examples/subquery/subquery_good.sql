select * from Employees
where
    DepartmentID in (
        select
            DepartmentID
        from Departments
        where
            Location = 'New York'
    );
