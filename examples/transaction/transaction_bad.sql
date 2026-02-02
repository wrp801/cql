BEGIN transaction;
update accounts set accounts.balance = accounts.balance - 100 WHERE accounts.id = 1;
UPDATE accounts SET accounts.balance = accounts.balance + 100 where accounts.id = 2;
commit;