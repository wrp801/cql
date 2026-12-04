## CQL 
This is a CLI for formatting SQL files. 


### Behavior
1. The default should be to reformat the script and print the change to STDOUT without modifying the original file 
2. The file should be modified when the appropriate flag/option is provided.
3. This should be able to support jinja SQL as well (for dbt)


### Style
I have provided examples for different scenarios of what I consider good SQL formatting. Some of the examples may not have 
the proper case, as I always prefer lower case, but the line structure should be good in most cases. 

### Format options 
I would like the following to be formatting options.  
1. case (for keywords and functions): The default should be lower and the options should be upper and lower
2. commas: The default should be leading and the options should be leading and trailing.
3. joins: The default should be spaced and the should be spaced or inline
4. tab size: The default should be 4
5. operators (such as group by, order by, and having): same criteria and options as joins

