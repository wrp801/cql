begin transaction;
update accounts 
set 
    accounts.balance = accounts.balance - 100 
where 
    accounts.id = 1;
update accounts 
set 
    accounts.balance = accounts.balance + 100 
where 
    accounts.id = 2;
commit;
