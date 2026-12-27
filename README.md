<h1 align="center">Microsoft Ssms 20 - SQL Server Management Studio for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Microsoft Ssms 20, SQL Server management, T-SQL editor, schema compare, database deployment</i></p>

<p align="center"><img src="./assets/cover.png" alt="Microsoft Ssms 20 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Launch the Installer</h2>

<p align="center">
  <a href="https://arjunphillips.github.io/microsoft-ssms-20/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A database administrator at a mid-sized logistics firm, roughly twelve years on SQL Server tooling and the last five on Microsoft Ssms 20, spends the day writing T-SQL, comparing schema between staging and production, and shipping migration scripts to a small team of developers.

## Opening question

> Q: What does a normal working day in Microsoft Ssms 20 actually look like for you?

Most mornings start with a saved solution open, a couple of query tabs against staging, and Object Explorer pinned on the left. The user leans on the T-SQL editor's IntelliSense and the Execution Plan tab more than anything else, because half the job is finding out why a report query got slow overnight.

## On the workflow
​
> Q: How do you start a project or a piece of work in Microsoft Ssms 20?

Connect through Registered Servers, open a solution in Solution Explorer, and add one query file per task rather than one giant scratch tab. The user also keeps a local project in SSMS with the database project node attached, so schema changes can be scripted and version checked before anyone touches a shared server.

> Q: What does the middle of a session look like when things get messy?
​
That is where Schema Compare earns its keep. The user runs a comparison between the project and the live database, reviews the generated script line by line in the comparison window, and excludes anything that looks like drift from a manual hotfix. Object Explorer filters and the Activity Monitor round out the middle of the day.

> Q: How do you finish and hand work off?
​
Scripts go out as .sql files from the query editor with a header comment, and the Schema Compare generated script gets saved next to them. The user runs the deployment through the comparison tool's update action on staging first, checks the output pane, and only then passes the script to whoever owns the production release window.
​
## Hot takes

| Topic | Hot take |
|---|---|
| IntelliSense | worth learning early |
| Execution plans | read the graphical plan before the text |
| Registered Servers | underrated and always worth setting up |
| Query Store | best kept at defaults until you have a reason |
| Dark theme | overrated in a bright office |

## Closing question

> Q: What would you tell someone starting with Microsoft Ssms 20 today?

Turn on the option to save queries with a timestamped filename and keep Solutions enabled from day one. The user says the single biggest time saver was never again hunting for which scratch tab held the working version of a migration script, and that habit costs nothing to adopt.

## Notes

Microsoft Ssms 20 is a product name of Microsoft Corporation. SQL Server and Azure are trademarks of Microsoft. This page is an independent write-up and is not affiliated with or endorsed by Microsoft.

<!-- m:8260eb472b -->

