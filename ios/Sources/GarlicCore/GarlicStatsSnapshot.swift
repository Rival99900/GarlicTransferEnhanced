import Foundation

/// Public aggregate response from GET /api/v1/stats (no authentication).
public struct GarlicStatsSnapshot:Codable,Sendable {
    public struct Totals:Codable,Sendable {
        public let done:Int
        public let failed:Int
        public let rate:String
        public let spm:Double
        public let total:Int
    }
    public struct Operation:Codable,Identifiable,Sendable {
        public let operation:String
        public let done:String
        public let failed:String
        public let rate:String
        public let total:String
        public var id:String {operation}
        public var doneCount:Int {Int(done) ?? 0}
        public var failedCount:Int {Int(failed) ?? 0}
        public var totalCount:Int {Int(total) ?? 0}
    }
    public let queued:Int
    public let workersOnline:Int
    public let onlineNow:Int
    public let totalUsers:Int
    public let usersPerDay:Double
    public let wau:Int
    public let weeklyJobs:Int
    public let stats:Totals
    public let opStats:[Operation]
    public let timestamp:Double
    public var updatedAt:Date {Date(timeIntervalSince1970:timestamp)}
    enum CodingKeys:String,CodingKey {
        case queued,workersOnline="workers_online",onlineNow="online_now",totalUsers="total_users"
        case usersPerDay="users_per_day",wau,weeklyJobs="weekly_jobs",stats,opStats="op_stats",timestamp
    }
    public static func parse(_ data:Data)throws->Self {
        let result=try JSONDecoder().decode(Self.self,from:data)
        func validRate(_ rate:String)->Bool {
            guard rate.hasSuffix("%"),let n=Double(rate.dropLast()),n.isFinite else{return false}
            return (0...100).contains(n)
        }
        guard [result.queued,result.workersOnline,result.onlineNow,result.totalUsers,result.wau,result.weeklyJobs,
               result.stats.done,result.stats.failed,result.stats.total].allSatisfy({$0>=0}),
              result.stats.done<=result.stats.total,result.stats.failed<=result.stats.total,
              result.usersPerDay.isFinite,result.usersPerDay>=0,result.stats.spm.isFinite,result.stats.spm>=0,
              result.timestamp.isFinite,result.timestamp>0,validRate(result.stats.rate),
              result.opStats.count<=100 else {throw WorkerError.invalid("Invalid statistics response")}
        var seen=Set<String>()
        for op in result.opStats {
            guard !op.operation.isEmpty,op.operation.utf8.count<=80,seen.insert(op.operation).inserted,
                  let done=Int(op.done),let failed=Int(op.failed),let total=Int(op.total),
                  done>=0,failed>=0,total>=0,done<=total,failed<=total,validRate(op.rate) else {
                throw WorkerError.invalid("Invalid operation statistics")
            }
        }
        return result
    }
}
